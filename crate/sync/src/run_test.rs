extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use anki::{Collection as _, Error as AnkiError, Flag, NewNote, NoteInfo, Review};
use chemistry::Chemistry;
use item::SLOT_LIST;
use jiff::civil::date;
use jiff::tz::TimeZone;
use process::Output;
use serde_json::{Value, json};
use setting::{Base, SettingMap, load_base, save_base};
use store::Store;
use subject::Subject as _;
use test_support::{
	FakeClock, FakeCollection, FakeDesktopFile, FakeRunner, FakeSubject, write_card_fixture,
};

use crate::error::Error;
use crate::report::{
	Adopted, Flagged, FsrsOutcome, NotAdded, Report, SettingKey, render_report, render_synced,
};
use crate::run::{Synced, World, run};

const CHEMISTRY_ADOPTED_HINT: &str = "add sources in item.toml and the wikipedia title in index.tsv, fill every empty picture field (caption, license, source, author) or replace with learn image, and run learn rank";
const ALPHA_BETA_STATUS: &str = "git status --porcelain --untracked-files=all -- alpha beta anki";

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	gold\telement\tGold\tAu\t79\tGold\n\
	iron\telement\tIron\tFe\t26\tIron\n";

const RANK: &str = "id\tkind\tviews\trank\tfirst\tlast\n\
	gold\telement\t10\t1\t2025-11-01\t2026-10-31\n";

const REVIEW_TIME: i64 = 1_795_908_600_000;

const LEARN_FILE: &str = "anki/learn.toml";
const DESKTOP_PROFILE: &[u8] = b"desktop_profile = \"p\"\n";

struct Repo {
	_directory: tempfile::TempDir,
	_setting_directory: tempfile::TempDir,
	root: PathBuf,
	setting_store: Store,
	store: Store,
	workspace: PathBuf,
}

fn item_text(id: &str, name: &str, symbol: &str, number: u16) -> String {
	format!(
		"hook = \"hook of {symbol}\"\nid = \"{id}\"\nkind = \"element\"\nname = \"{name}\"\nnumber = {number}\nsources = [\"https://example.org\"]\nsymbol = \"{symbol}\"\ntags = [\"metal\"]\n\n[[picture]]\nauthor = \"A\"\ncaption = \"Cap\"\nfile = \"picture-1.jpg\"\nkind = \"nature\"\nlicense = \"CC0\"\nslot = 1\nsource = \"https://example.org/i\"\n"
	)
}

fn repo() -> Repo {
	let directory = tempfile::tempdir().unwrap();
	let workspace = directory.path().to_path_buf();
	let root = workspace.join("chemistry");
	fs::create_dir_all(&root).unwrap();
	write_card_fixture(&root.join("card")).unwrap();
	fs::write(root.join("index.tsv"), INDEX).unwrap();
	fs::write(root.join("rank.tsv"), RANK).unwrap();
	for (id, name, symbol, number) in [("gold", "Gold", "Au", 79), ("iron", "Iron", "Fe", 26)] {
		fs::create_dir_all(root.join(id)).unwrap();
		fs::write(
			root.join(id).join("item.toml"),
			item_text(id, name, symbol, number),
		)
		.unwrap();
		fs::write(root.join(id).join("picture-1.jpg"), id).unwrap();
	}
	let store = Store::new(root.clone());
	let setting_directory = tempfile::tempdir().unwrap();
	let setting_store = Store::new(setting_directory.path().to_path_buf());
	setting_store.write(LEARN_FILE, DESKTOP_PROFILE).unwrap();
	Repo {
		_directory: directory,
		_setting_directory: setting_directory,
		root,
		setting_store,
		store,
		workspace,
	}
}

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 11, 29)
			.at(0, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn clean_runner() -> FakeRunner {
	let runner = FakeRunner::new();
	runner.respond(
		"git status --porcelain --untracked-files=all -- chemistry anki",
		Output {
			success: true,
			stdout: String::new(),
			stderr: String::new(),
		},
	);
	runner
}

fn synced_on(repo: &Repo, collection: &FakeCollection) -> Result<Synced, Error> {
	let runner = clean_runner();
	let clock = clock();
	run(&World {
		clock: &clock,
		collection,
		desktop: &FakeDesktopFile::new(),
		repo_root: &repo.workspace,
		runner: &runner,
		setting_store: &repo.setting_store,
		subject_list: &[&Chemistry],
	})
}

fn run_on(repo: &Repo, collection: &FakeCollection) -> Result<Report, Error> {
	let synced = synced_on(repo, collection)?;
	synced.outcome?;
	Ok(synced.report)
}

fn note_of(collection: &FakeCollection, id: &str) -> NoteInfo {
	let found = collection.find_notes("note:learn-chemistry").unwrap();
	collection
		.notes_info(&found)
		.unwrap()
		.into_iter()
		.find(|note| note.field.get("id").is_some_and(|value| value == id))
		.unwrap()
}

fn edit_note(collection: &FakeCollection, id: &str, key: &str, value: &str) {
	let note = note_of(collection, id);
	collection
		.update_note_fields(
			note.note_id,
			&BTreeMap::from([(key.to_owned(), value.to_owned())]),
		)
		.unwrap();
}

fn read(repo: &Repo, path: &str) -> String {
	fs::read_to_string(repo.root.join(path)).unwrap()
}

fn id_list(list: &[&str]) -> Vec<String> {
	list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn first_run_creates_every_note() {
	let repo = repo();
	let collection = FakeCollection::new();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			created: id_list(&["gold", "iron"]),
			..Report::default()
		}
	);
	assert_eq!(
		collection
			.find_notes("deck:learn::chemistry")
			.unwrap()
			.len(),
		2
	);
	let gold = note_of(&collection, "gold");
	assert_eq!(gold.field["name"], "Gold");
	assert_eq!(
		gold.field["rank"],
		"<span class=\"least\">1</span><span class=\"of\">1</span><span class=\"views\">100%</span>"
	);
	assert_eq!(
		gold.field["picture_1"],
		"<img src=\"learn-chemistry-gold-1.jpg\">"
	);
	assert_eq!(gold.tag_list, ["metal"]);
	assert_eq!(note_of(&collection, "iron").field["rank"], "");
	assert_eq!(
		collection
			.retrieve_media_file("learn-chemistry-iron-1.jpg")
			.unwrap(),
		Some(b"iron".to_vec())
	);
	let state = read(&repo, "sync.tsv");
	assert!(state.starts_with("id\tmodified\tmastered\tflag\ngold\t"));
	assert!(state.contains("\tfalse\t\niron\t"));
}

#[test]
fn second_run_changes_nothing() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let state = read(&repo, "sync.tsv");

	let second = run_on(&repo, &collection).unwrap();

	assert_eq!(second, Report::default());
	assert_eq!(read(&repo, "sync.tsv"), state);

	edit_note(&collection, "gold", "uses", "<div>a</div><div>b</div>");
	let pulled = run_on(&repo, &collection).unwrap();
	assert_eq!(
		pulled,
		Report {
			pulled: id_list(&["gold"]),
			..Report::default()
		}
	);
	assert!(read(&repo, "gold/item.toml").contains("uses = \"\"\"\na\nb\"\"\"\n"));
	let state_after_pull = read(&repo, "sync.tsv");

	let third = run_on(&repo, &collection).unwrap();

	assert_eq!(third, Report::default());
	assert_eq!(read(&repo, "sync.tsv"), state_after_pull);
}

#[test]
fn repo_edit_is_pushed() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let edited = item_text("iron", "Iron", "Fe", 26)
		.replace("hook of Fe", "Hard")
		.replace("[\"metal\"]", "[\"metal\", \"hard\"]");
	fs::write(repo.root.join("iron/item.toml"), edited).unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pushed: id_list(&["iron"]),
			..Report::default()
		}
	);
	let iron = note_of(&collection, "iron");
	assert_eq!(iron.field["hook"], "Hard");
	assert_eq!(iron.tag_list, ["metal", "hard"]);
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
}

fn tag_iron_todo(repo: &Repo) {
	let tagged =
		item_text("iron", "Iron", "Fe", 26).replace("[\"metal\"]", "[\"metal\", \"todo\"]");
	fs::write(repo.root.join("iron/item.toml"), tagged).unwrap();
}

#[test]
fn todo_item_without_note_is_held_back() {
	let repo = repo();
	tag_iron_todo(&repo);
	let collection = FakeCollection::new();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			created: id_list(&["gold"]),
			held: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert_eq!(
		collection
			.find_notes("deck:learn::chemistry")
			.unwrap()
			.len(),
		1
	);
	assert_eq!(
		collection
			.retrieve_media_file("learn-chemistry-iron-1.jpg")
			.unwrap(),
		None
	);
	let state = read(&repo, "sync.tsv");
	assert!(state.lines().any(|line| line.starts_with("gold\t")));
	assert!(!state.lines().any(|line| line.starts_with("iron\t")));
}

#[test]
fn todo_item_is_created_once_tag_removed() {
	let repo = repo();
	tag_iron_todo(&repo);
	let collection = FakeCollection::new();
	let held = run_on(&repo, &collection).unwrap();
	assert_eq!(held.held, id_list(&["iron"]));
	fs::write(
		repo.root.join("iron/item.toml"),
		item_text("iron", "Iron", "Fe", 26),
	)
	.unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			created: id_list(&["iron"]),
			..Report::default()
		}
	);
}

#[test]
fn todo_item_with_row_and_no_note_is_deleted() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	tag_iron_todo(&repo);
	collection.delete_note(note_of(&collection, "iron").note_id);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			deleted_in_repo: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert!(!repo.root.join("iron").exists());
}

#[test]
fn todo_item_with_note_still_syncs() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let edited = item_text("iron", "Iron", "Fe", 26)
		.replace("hook of Fe", "Hard")
		.replace("[\"metal\"]", "[\"metal\", \"todo\"]");
	fs::write(repo.root.join("iron/item.toml"), edited).unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pushed: id_list(&["iron"]),
			..Report::default()
		}
	);
	let iron = note_of(&collection, "iron");
	assert_eq!(iron.field["hook"], "Hard");
	assert_eq!(iron.tag_list, ["metal"]);
}

#[test]
fn anki_edit_is_pulled_not_pushed() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	edit_note(&collection, "gold", "name", "Aurum");
	let edited_modified = note_of(&collection, "gold").modified;

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pulled: id_list(&["gold"]),
			..Report::default()
		}
	);
	assert!(read(&repo, "gold/item.toml").contains("name = \"Aurum\""));
	assert_eq!(note_of(&collection, "gold").field["name"], "Aurum");
	assert_eq!(note_of(&collection, "gold").modified, edited_modified);
}

#[test]
fn note_without_record_is_pulled() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	repo.store.remove("sync.tsv").unwrap();
	edit_note(&collection, "gold", "hook", "From phone");
	fs::write(
		repo.root.join("iron/item.toml"),
		item_text("iron", "Iron", "Fe", 26).replace("hook of Fe", "Lost edit"),
	)
	.unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pulled: id_list(&["gold", "iron"]),
			..Report::default()
		}
	);
	assert!(read(&repo, "gold/item.toml").contains("hook = \"From phone\""));
	assert!(read(&repo, "iron/item.toml").contains("hook = \"hook of Fe\""));
}

#[test]
fn note_deleted_in_anki_deletes_item() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	collection.delete_note(note_of(&collection, "iron").note_id);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			deleted_in_repo: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert!(!repo.root.join("iron").exists());
	assert!(!read(&repo, "index.tsv").contains("iron"));
	assert!(!has_row(&repo, "iron"));
	assert!(has_row(&repo, "gold"));
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
}

#[test]
fn one_note_missing_of_two_is_deleted() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	collection.delete_note(note_of(&collection, "gold").note_id);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			deleted_in_repo: id_list(&["gold"]),
			..Report::default()
		}
	);
	assert!(!repo.root.join("gold").exists());
	assert!(!repo.root.join("rank.tsv").exists());
	assert!(repo.root.join("iron/item.toml").exists());
	assert_eq!(
		collection.find_notes("note:learn-chemistry").unwrap().len(),
		1
	);
}

#[test]
fn every_note_missing_stops_before_any_change() {
	let repo = repo();
	let _first = run_on(&repo, &FakeCollection::new()).unwrap();
	let state = read(&repo, "sync.tsv");
	fs::create_dir_all(repo.workspace.join("anki/media")).unwrap();
	fs::write(repo.workspace.join("anki/media/pic.png"), "pic").unwrap();
	let collection = FakeCollection::new();
	collection.fail_call("create_deck", 0);
	collection.fail_call("set_settings", 0);

	let outcome = run_on(&repo, &collection);

	assert_eq!(
		outcome,
		Err(Error::EveryNoteMissing("chemistry".to_owned()))
	);
	assert!(repo.root.join("gold/item.toml").exists());
	assert!(repo.root.join("iron/item.toml").exists());
	assert_eq!(read(&repo, "index.tsv"), INDEX);
	assert_eq!(read(&repo, "sync.tsv"), state);
	assert_eq!(collection.retrieve_media_file("pic.png").unwrap(), None);
	assert_eq!(
		collection.find_notes("note:learn-chemistry").unwrap().len(),
		0
	);
	assert_eq!(collection.css_of("learn-chemistry"), None);
}

#[test]
fn edited_note_id_stops_before_any_change() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	edit_note(&collection, "iron", "id", "Iron");
	let state = read(&repo, "sync.tsv");
	let note_before = note_of(&collection, "Iron");
	collection.fail_call("set_settings", 0);

	let outcome = run_on(&repo, &collection);

	assert_eq!(
		outcome,
		Err(Error::EditedNoteId {
			dir: "chemistry".to_owned(),
			id: "Iron".to_owned(),
			item: "iron".to_owned(),
		})
	);
	assert!(repo.root.join("gold/item.toml").exists());
	assert!(repo.root.join("iron/item.toml").exists());
	assert_eq!(read(&repo, "index.tsv"), INDEX);
	assert_eq!(read(&repo, "sync.tsv"), state);
	assert_eq!(note_of(&collection, "Iron"), note_before);
	assert_eq!(
		collection.find_notes("note:learn-chemistry").unwrap().len(),
		2
	);
}

fn add_item(repo: &Repo, id: &str, name: &str, symbol: &str, number: u16) {
	fs::create_dir_all(repo.root.join(id)).unwrap();
	fs::write(
		repo.root.join(id).join("item.toml"),
		item_text(id, name, symbol, number),
	)
	.unwrap();
	fs::write(repo.root.join(id).join("picture-1.jpg"), id).unwrap();
	let index = read(repo, "index.tsv");
	fs::write(
		repo.root.join("index.tsv"),
		format!("{index}{id}\telement\t{name}\t{symbol}\t{number}\t{name}\n"),
	)
	.unwrap();
}

fn drop_item(repo: &Repo, id: &str) {
	fs::remove_dir_all(repo.root.join(id)).unwrap();
	let kept: Vec<String> = read(repo, "index.tsv")
		.lines()
		.filter(|line| !line.starts_with(&format!("{id}\t")))
		.map(str::to_owned)
		.collect();
	fs::write(
		repo.root.join("index.tsv"),
		format!("{}\n", kept.join("\n")),
	)
	.unwrap();
}

#[test]
fn run_creates_adopts_and_deletes_on_both_sides_at_once() {
	let repo = repo();
	let collection = FakeCollection::new();
	add_item(&repo, "copper", "Copper", "Cu", 29);
	add_item(&repo, "tin", "Tin", "Sn", 50);
	add_item(&repo, "lead", "Lead", "Pb", 82);
	let _first = run_on(&repo, &collection).unwrap();
	collection.delete_note(note_of(&collection, "copper").note_id);
	drop_item(&repo, "tin");
	drop_item(&repo, "lead");
	collection.delete_note(note_of(&collection, "lead").note_id);
	add_item(&repo, "nickel", "Nickel", "Ni", 28);
	let _zinc = add_zinc_note(&collection);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			adopted: vec![Adopted {
				id: "zinc".to_owned(),
				hint: CHEMISTRY_ADOPTED_HINT,
			}],
			created: id_list(&["nickel"]),
			deleted_in_anki: id_list(&["tin"]),
			deleted_in_repo: id_list(&["copper"]),
			..Report::default()
		}
	);
	for id in ["copper", "tin", "lead"] {
		assert!(!repo.root.join(id).exists(), "{id}");
		assert!(!has_row(&repo, id), "{id}");
	}
	for id in ["gold", "iron", "nickel", "zinc"] {
		assert!(repo.root.join(id).join("item.toml").exists(), "{id}");
		assert!(has_row(&repo, id), "{id}");
	}
	assert_eq!(
		read(&repo, "index.tsv"),
		format!("{INDEX}nickel\telement\tNickel\tNi\t28\tNickel\nzinc\telement\tZinc\tZn\t30\t\n")
	);
	let note_id_list: Vec<String> = collection
		.notes_info(&collection.find_notes("note:learn-chemistry").unwrap())
		.unwrap()
		.into_iter()
		.map(|note| note.field["id"].clone())
		.collect();
	assert_eq!(note_id_list.len(), 4);
	for id in ["gold", "iron", "nickel", "zinc"] {
		assert!(note_id_list.contains(&id.to_owned()), "{id}");
	}
}

fn add_zinc_note(collection: &FakeCollection) -> u64 {
	collection.store_media_file("roof.png", b"roof").unwrap();
	let field = [
		("id", "zinc"),
		("kind", "element"),
		("name", "Zinc"),
		("symbol", "Zn"),
		("number", "30"),
		("hook", "Galvanised steel"),
		("picture_1", "<img src=\"roof.png\">"),
		("picture_kind_1", "use"),
		("caption_1", "Roof"),
	]
	.into_iter()
	.map(|(key, value)| (key.to_owned(), value.to_owned()))
	.collect();
	collection
		.add_note(&NewNote {
			deck: "learn::chemistry".to_owned(),
			field,
			model: "learn-chemistry".to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap()
}

#[test]
fn unknown_note_without_kind_is_reported_and_left_alone() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let id = add_note_with_id(&collection, "mystery");

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			not_added: vec![NotAdded {
				id: "mystery".to_owned(),
				reason: "kind: unknown kind ".to_owned(),
			}],
			..Report::default()
		}
	);
	assert_eq!(
		collection.notes_info(&[id]).unwrap()[0].field["id"],
		"mystery"
	);
	assert!(!repo.root.join("mystery").exists());
}

#[test]
fn run_reports_added_from_anki() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let note = add_zinc_note(&collection);
	let modified = collection.notes_info(&[note]).unwrap()[0].modified;

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			adopted: vec![Adopted {
				id: "zinc".to_owned(),
				hint: CHEMISTRY_ADOPTED_HINT,
			}],
			..Report::default()
		}
	);
	assert!(read(&repo, "zinc/item.toml").starts_with("id = \"zinc\"\n"));
	assert_eq!(
		fs::read(repo.root.join("zinc/picture-1.png")).unwrap(),
		b"roof"
	);
	assert!(read(&repo, "index.tsv").ends_with("zinc\telement\tZinc\tZn\t30\t\n"));
	assert!(read(&repo, "sync.tsv").contains(&format!("zinc\t{modified}\tfalse\t\n")));
	let message = run_on(&repo, &collection).unwrap_err().to_string();
	assert!(message.starts_with("zinc: "), "{message}");
	for needle in ["picture 1 license is missing", "no source"] {
		assert!(message.contains(needle), "{message}");
	}
}

#[test]
fn adopt_failure_stops_the_run() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let _note = add_zinc_note(&collection);

	assert!(with_mode(&repo.root.join("index.tsv"), 0o444, || matches!(
		run_on(&repo, &collection),
		Err(Error::Store(_))
	)));
	assert!(!repo.root.join("zinc/item.toml").exists());
}

fn add_lead_note(collection: &FakeCollection) {
	let field = [
		("id", "lead"),
		("kind", "element"),
		("name", "Lead"),
		("symbol", "Pb"),
		("number", "82"),
		("hook", "Old pipes"),
		("picture_1", "<img src=\"roof.png\">"),
		("picture_kind_1", "use"),
		("caption_1", "Pipe"),
	]
	.into_iter()
	.map(|(key, value)| (key.to_owned(), value.to_owned()))
	.collect();
	let _note = collection
		.add_note(&NewNote {
			deck: "learn::chemistry".to_owned(),
			field,
			model: "learn-chemistry".to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap();
}

#[test]
fn adopt_failure_keeps_row_of_note_adopted_before_it() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let _zinc = add_zinc_note(&collection);
	add_lead_note(&collection);
	collection.fail_call("retrieve_media_file", 1);

	let result = run_on(&repo, &collection);

	assert!(matches!(result, Err(Error::Anki(_))), "{result:?}");
	assert!(repo.root.join("lead/item.toml").exists());
	assert!(!repo.root.join("zinc/item.toml").exists());
	let state = read(&repo, "sync.tsv");
	for id in ["gold", "iron", "lead"] {
		assert!(state.contains(&format!("\n{id}\t")), "{state}");
	}
}

#[test]
fn failed_setting_leaves_unknown_note_unadopted() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let _zinc = add_zinc_note(&collection);
	collection.fail_call("set_settings", 0);

	let result = run_on(&repo, &collection);

	assert!(matches!(result, Err(Error::Anki(_))), "{result:?}");
	assert!(!repo.root.join("zinc").exists());
}

fn has_row(repo: &Repo, id: &str) -> bool {
	read(repo, "sync.tsv")
		.lines()
		.any(|line| line.starts_with(&format!("{id}\t")))
}

#[test]
fn item_removed_from_repo_deletes_its_note() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let note_id = note_of(&collection, "iron").note_id;
	fs::remove_dir_all(repo.root.join("iron")).unwrap();
	let sync_before = collection.sync_count();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			deleted_in_anki: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert_eq!(collection.notes_info(&[note_id]).unwrap(), []);
	assert!(!repo.root.join("iron").exists());
	assert!(collection.sync_count() > sync_before);
	assert!(!has_row(&repo, "iron"));
	assert!(has_row(&repo, "gold"));
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
}

#[test]
fn removed_item_row_goes_once_note_is_deleted_in_anki() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	fs::remove_dir_all(repo.root.join("iron")).unwrap();
	collection.delete_note(note_of(&collection, "iron").note_id);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert!(!has_row(&repo, "iron"));
	assert!(has_row(&repo, "gold"));
}

#[test]
fn inline_picture_array_stops_before_anki() {
	let repo = repo();
	fs::write(
		repo.root.join("gold/item.toml"),
		item_text("gold", "Gold", "Au", 79).replace(
			"\n[[picture]]\nauthor = \"A\"\ncaption = \"Cap\"\nfile = \"picture-1.jpg\"\nkind = \"nature\"\nlicense = \"CC0\"\nslot = 1\nsource = \"https://example.org/i\"\n",
			"picture = [{ author = \"A\", caption = \"Cap\", file = \"picture-1.jpg\", kind = \"nature\", license = \"CC0\", slot = 1, source = \"https://example.org/i\" }]\n",
		),
	)
	.unwrap();
	let collection = FakeCollection::new();

	assert_eq!(
		run_on(&repo, &collection),
		Err(Error::Subject(subject::Error::Item {
			id: "gold".to_owned(),
			message: "picture must be written as [[picture]] tables".to_owned(),
		}))
	);
	assert_eq!(collection.sync_count(), 0);
}

#[test]
fn invalid_item_stops_before_anki() {
	let repo = repo();
	fs::write(
		repo.root.join("gold/item.toml"),
		item_text("gold", "Gold", "Au", 79).replace("id = \"gold\"", "id = \"other\""),
	)
	.unwrap();
	let collection = FakeCollection::new();

	let outcome = run_on(&repo, &collection);

	assert_eq!(
		outcome,
		Err(Error::Subject(subject::Error::Item {
			id: "gold".to_owned(),
			message: "id differs from its directory name, id is not in index.tsv".to_owned(),
		}))
	);
	assert_eq!(collection.sync_count(), 0);
	assert!(repo.store.read("sync.tsv").unwrap().is_none());
}

#[test]
fn unparsable_item_error_names_its_id() {
	let repo = repo();
	fs::write(
		repo.root.join("gold/item.toml"),
		item_text("gold", "Gold", "Au", 79).replace("hook = \"hook of Au\"\n", ""),
	)
	.unwrap();

	let error = run_on(&repo, &FakeCollection::new()).unwrap_err();

	assert!(
		matches!(&error, Error::Subject(subject::Error::Item { id, message: _message }) if id == "gold")
	);
	assert!(error.to_string().starts_with("gold: "));
	assert!(error.to_string().contains("hook"));
}

#[test]
fn syncs_anki_before_and_after() {
	let repo = repo();
	let collection = FakeCollection::new();

	let _report = run_on(&repo, &collection).unwrap();

	assert_eq!(collection.sync_count(), 2);
}

#[test]
fn missing_rank_file_gives_empty_rank() {
	let repo = repo();
	repo.store.remove("rank.tsv").unwrap();
	let collection = FakeCollection::new();

	let _report = run_on(&repo, &collection).unwrap();

	assert_eq!(note_of(&collection, "gold").field["rank"], "");
}

#[test]
fn invalid_rank_file_fails() {
	let repo = repo();
	fs::write(repo.root.join("rank.tsv"), "wrong\n").unwrap();

	let error = run_on(&repo, &FakeCollection::new()).unwrap_err();

	assert!(matches!(
		&error,
		Error::Subject(subject::Error::Load(message)) if message.starts_with("rank.tsv: ")
	));
	assert!(error.to_string().starts_with("rank.tsv: "));
}

#[test]
fn invalid_state_file_fails() {
	let repo = repo();
	fs::write(repo.root.join("sync.tsv"), "wrong\n").unwrap();

	assert!(matches!(
		run_on(&repo, &FakeCollection::new()),
		Err(error) if error.to_string().starts_with("sync.tsv:")
	));
}

#[test]
fn bridge_down_fails() {
	let repo = repo();
	let collection = FakeCollection::new();
	collection.set_bridge_down();

	assert_eq!(
		run_on(&repo, &collection),
		Err(Error::Anki(AnkiError::Bridge(
			FakeCollection::BRIDGE_DOWN.to_owned()
		)))
	);
}

#[test]
fn world_debug_is_opaque() {
	let repo = repo();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let clock = clock();
	let world = World {
		clock: &clock,
		collection: &collection,
		desktop: &FakeDesktopFile::new(),
		repo_root: &repo.workspace,
		runner: &runner,
		setting_store: &repo.setting_store,
		subject_list: &[&Chemistry],
	};

	assert_eq!(format!("{world:?}"), "World { .. }");
}

#[test]
fn unwritable_state_file_fails() {
	let repo = repo();
	let path = repo.root.join("sync.tsv");
	fs::write(&path, "id\tmodified\tmastered\n").unwrap();
	let mut permission = fs::metadata(&path).unwrap().permissions();
	permission.set_readonly(true);
	fs::set_permissions(&path, permission).unwrap();

	assert!(matches!(
		run_on(&repo, &FakeCollection::new()),
		Err(Error::Store(_))
	));
}

fn fails(repo: &Repo, collection: &FakeCollection) -> bool {
	matches!(run_on(repo, collection), Err(Error::Anki(_)))
}

fn with_mode(path: &Path, mode: u32, action: impl FnOnce() -> bool) -> bool {
	fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
	let outcome = action();
	fs::set_permissions(path, Permissions::from_mode(0o755)).unwrap();
	outcome
}

#[test]
fn missing_index_is_store_error() {
	let repo = repo();
	repo.store.remove("index.tsv").unwrap();

	assert!(matches!(
		run_on(&repo, &FakeCollection::new()),
		Err(Error::Subject(subject::Error::Store(_)))
	));
}

#[test]
fn unlistable_root_is_store_error() {
	let repo = repo();

	assert!(with_mode(&repo.root, 0o311, || matches!(
		run_on(&repo, &FakeCollection::new()),
		Err(Error::Subject(subject::Error::Store(_)))
	)));
}

#[test]
fn unreadable_item_is_store_error() {
	let repo = repo();
	let item_file = repo.root.join("gold/item.toml");

	assert!(with_mode(&item_file, 0o200, || matches!(
		run_on(&repo, &FakeCollection::new()),
		Err(Error::Subject(subject::Error::Store(_)))
	)));
}

#[test]
fn picture_path_holding_a_directory_is_missing() {
	let repo = repo();
	fs::remove_file(repo.root.join("gold/picture-1.jpg")).unwrap();
	fs::create_dir_all(repo.root.join("gold/picture-1.jpg")).unwrap();

	assert_eq!(
		run_on(&repo, &FakeCollection::new()),
		Err(Error::Subject(subject::Error::Item {
			id: "gold".to_owned(),
			message: "picture 1 file is missing".to_owned(),
		}))
	);
}

#[test]
fn unlistable_item_dir_is_store_error() {
	let repo = repo();

	assert!(with_mode(&repo.root.join("gold"), 0o311, || matches!(
		run_on(&repo, &FakeCollection::new()),
		Err(Error::Subject(subject::Error::Store(_)))
	)));
}

#[test]
fn unreadable_rank_file_is_load_error() {
	let repo = repo();
	fs::remove_file(repo.root.join("rank.tsv")).unwrap();
	fs::create_dir_all(repo.root.join("rank.tsv")).unwrap();
	let path = repo.root.join("rank.tsv").display().to_string();

	let error = run_on(&repo, &FakeCollection::new()).unwrap_err();

	assert!(matches!(
		&error,
		Error::Subject(subject::Error::Load(message)) if message.starts_with(&path)
	));
	assert!(error.to_string().starts_with(&path));
}

#[test]
fn missing_card_file_is_error() {
	let repo = repo();
	repo.store.remove("card/style.css").unwrap();

	assert_eq!(
		run_on(&repo, &FakeCollection::new()),
		Err(Error::Subject(subject::Error::MissingFile(
			"card/style.css".to_owned()
		)))
	);
}

#[test]
fn every_anki_call_failure_is_reported() {
	for (action, skip) in [
		("add_note", 0),
		("create_deck", 0),
		("create_model", 0),
		("find_notes", 0),
		("notes_info", 0),
		("notes_info", 1),
		("store_media_file", 0),
		("sync", 1),
	] {
		let repo = repo();
		let collection = FakeCollection::new();
		collection.fail_call(action, skip);

		assert!(fails(&repo, &collection), "{action} {skip}");
	}
}

#[test]
fn push_failures_are_reported() {
	for action in ["update_note_fields", "add_tags", "store_media_file"] {
		let repo = repo();
		let collection = FakeCollection::new();
		let _first = run_on(&repo, &collection).unwrap();
		let edited = item_text("iron", "Iron", "Fe", 26)
			.replace("hook of Fe", "Hard")
			.replace("[\"metal\"]", "[\"metal\", \"hard\"]");
		fs::write(repo.root.join("iron/item.toml"), edited).unwrap();
		fs::write(repo.root.join("iron/picture-1.jpg"), "other").unwrap();
		collection.fail_call(action, 0);

		assert!(fails(&repo, &collection), "{action}");
	}
}

#[test]
fn unchanged_note_with_new_picture_fails_on_media_store() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	fs::write(repo.root.join("iron/picture-1.jpg"), "other").unwrap();
	collection.fail_call("store_media_file", 0);

	assert!(fails(&repo, &collection));
}

#[test]
fn unwritable_item_on_pull_is_store_error() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	edit_note(&collection, "gold", "name", "Aurum");
	let item_file = repo.root.join("gold/item.toml");

	assert!(with_mode(&item_file, 0o444, || matches!(
		run_on(&repo, &collection),
		Err(Error::Store(_))
	)));
}

#[test]
fn failed_item_removal_is_subject_error_and_keeps_the_row() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	collection.delete_note(note_of(&collection, "iron").note_id);
	let index_file = repo.root.join("index.tsv");

	assert!(with_mode(&index_file, 0o444, || matches!(
		run_on(&repo, &collection),
		Err(Error::Subject(_))
	)));
	assert!(has_row(&repo, "iron"));
	assert!(repo.root.join("iron/item.toml").exists());
}

#[test]
fn tag_only_repo_edit_is_pushed() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	fs::write(
		repo.root.join("iron/item.toml"),
		item_text("iron", "Iron", "Fe", 26).replace("[\"metal\"]", "[\"metal\", \"hard\"]"),
	)
	.unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pushed: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert_eq!(note_of(&collection, "iron").tag_list, ["metal", "hard"]);
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
}

#[test]
fn lost_state_over_unchanged_items_pulls_nothing() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let state = read(&repo, "sync.tsv");
	repo.store.remove("sync.tsv").unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(read(&repo, "sync.tsv"), state);
}

#[test]
fn lost_state_run_restores_missing_item_tag() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let gold = note_of(&collection, "gold");
	collection.remove_tags(&[gold.note_id], "metal").unwrap();
	repo.store.remove("sync.tsv").unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(note_of(&collection, "gold").tag_list, ["metal"]);
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
}

fn add_note_with_id(collection: &FakeCollection, id: &str) -> u64 {
	collection
		.add_note(&NewNote {
			deck: "learn::chemistry".to_owned(),
			field: BTreeMap::from([("id".to_owned(), id.to_owned())]),
			model: "learn-chemistry".to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap()
}

#[test]
fn duplicate_id_notes_fail_before_any_write() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let _duplicate = add_note_with_id(&collection, "gold");
	edit_note(&collection, "iron", "name", "Fer");
	let item_before = read(&repo, "iron/item.toml");
	let state_before = read(&repo, "sync.tsv");

	let outcome = run_on(&repo, &collection);

	assert_eq!(
		outcome,
		Err(Error::DuplicateNote {
			count: 2,
			id: "gold".to_owned(),
		})
	);
	assert_eq!(read(&repo, "iron/item.toml"), item_before);
	assert_eq!(read(&repo, "sync.tsv"), state_before);
}

#[test]
fn note_without_id_is_reported_by_note_id() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let nameless = add_note_with_id(&collection, "");

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			not_added: vec![NotAdded {
				id: format!("note {nameless}"),
				reason: "no id".to_owned(),
			}],
			..Report::default()
		}
	);
}

#[test]
fn missing_card_file_stops_before_anki() {
	let repo = repo();
	repo.store.remove("card/style.css").unwrap();
	let collection = FakeCollection::new();

	assert!(matches!(
		run_on(&repo, &collection),
		Err(Error::Subject(subject::Error::MissingFile(_)))
	));
	assert_eq!(collection.sync_count(), 0);
}

#[test]
fn failed_tag_add_on_pull_is_reported() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let gold = note_of(&collection, "gold");
	collection.remove_tags(&[gold.note_id], "metal").unwrap();
	repo.store.remove("sync.tsv").unwrap();
	collection.fail_call("add_tags", 0);

	assert!(fails(&repo, &collection));
}

fn card_of(collection: &FakeCollection, id: &str, ord: usize) -> u64 {
	note_of(collection, id).card_list[ord]
}

fn tag_list_of(collection: &FakeCollection, id: &str) -> Vec<String> {
	note_of(collection, id).tag_list
}

fn set_repo_progress(repo: &Repo, id: &str, text: &str) {
	fs::write(repo.root.join(id).join("progress.toml"), text).unwrap();
}

fn snapshot(repo: &Repo) -> Vec<String> {
	["sync.tsv", "gold/progress.toml", "gold/item.toml"]
		.iter()
		.map(|path| read(repo, path))
		.collect()
}

#[test]
fn writes_progress_per_item() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	assert!(read(&repo, "iron/progress.toml").contains("[symbol]\nmature = false\n"));
	let card = card_of(&collection, "gold", 0);
	collection.seed_reviews(
		card,
		vec![
			Review {
				ease: 3,
				interval: 3,
				time_ms: REVIEW_TIME,
			},
			Review {
				ease: 3,
				interval: 25,
				time_ms: REVIEW_TIME + 86_400_000 * 22,
			},
		],
	);
	collection.set_card_state(card, false, 25, 2);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(
		read(&repo, "gold/progress.toml"),
		"[fact]\nfirst_seen = 2026-11-28\nfirst_mature = 2026-12-20\nmature = true\nreviews = 2\nlapses = 2\n\n[name]\nmature = false\nreviews = 0\nlapses = 0\n\n[number]\nmature = false\nreviews = 0\nlapses = 0\n\n[picture_1]\nmature = false\nreviews = 0\nlapses = 0\n\n[symbol]\nmature = false\nreviews = 0\nlapses = 0\n\n[table]\nmature = false\nreviews = 0\nlapses = 0\n"
	);
	let before = snapshot(&repo);
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
	assert_eq!(snapshot(&repo), before);
}

#[test]
fn progress_is_not_rewritten_when_text_is_same() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let path = repo.root.join("gold/progress.toml");

	assert!(with_mode(&path, 0o444, || run_on(&repo, &collection).is_ok()));
}

#[test]
fn phone_tag_writes_mastered_date() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let gold = note_of(&collection, "gold");
	collection.add_tags(&[gold.note_id], "mastered").unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert!(read(&repo, "gold/progress.toml").starts_with("mastered = 2026-11-29\n"));
	assert!(read(&repo, "sync.tsv").contains("gold\t"));
	assert!(read(&repo, "sync.tsv").contains("\ttrue\t\n"));
	assert_eq!(tag_list_of(&collection, "gold"), ["metal", "mastered"]);
	let before = snapshot(&repo);
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
	assert_eq!(snapshot(&repo), before);
}

#[test]
fn repo_mastered_adds_tag() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	set_repo_progress(&repo, "gold", "mastered = 2026-11-01\n");

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(tag_list_of(&collection, "gold"), ["metal", "mastered"]);
	assert!(read(&repo, "gold/progress.toml").starts_with("mastered = 2026-11-01\n"));
	assert!(read(&repo, "sync.tsv").contains("gold\t"));
	assert!(read(&repo, "sync.tsv").contains("\ttrue\t\niron\t"));
}

#[test]
fn mastered_change_then_quiet_run() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	set_repo_progress(&repo, "gold", "mastered = 2026-11-01\n");
	let _second = run_on(&repo, &collection).unwrap();
	let before = snapshot(&repo);

	let third = run_on(&repo, &collection).unwrap();

	assert_eq!(third, Report::default());
	assert_eq!(snapshot(&repo), before);
}

#[test]
fn repo_unmaster_removes_tag() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	set_repo_progress(&repo, "gold", "mastered = 2026-11-01\n");
	let _second = run_on(&repo, &collection).unwrap();
	set_repo_progress(&repo, "gold", "");

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(tag_list_of(&collection, "gold"), ["metal"]);
	assert!(!read(&repo, "gold/progress.toml").contains("mastered"));
	assert!(!read(&repo, "sync.tsv").contains("true"));
	let before = snapshot(&repo);
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
	assert_eq!(snapshot(&repo), before);
}

#[test]
fn tag_removed_only_in_anki_is_re_added() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	set_repo_progress(&repo, "gold", "mastered = 2026-11-01\n");
	let _second = run_on(&repo, &collection).unwrap();
	let gold = note_of(&collection, "gold");
	collection.remove_tags(&[gold.note_id], "mastered").unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(tag_list_of(&collection, "gold"), ["metal", "mastered"]);
}

#[test]
fn item_tag_named_mastered_is_never_applied() {
	let repo = repo();
	let collection = FakeCollection::new();
	let edited = item_text("gold", "Gold", "Au", 79).replace("[\"metal\"]", "[\"mastered\"]");
	fs::write(repo.root.join("gold/item.toml"), edited).unwrap();

	let _first = run_on(&repo, &collection).unwrap();

	assert_eq!(tag_list_of(&collection, "gold"), Vec::<String>::new());
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
	assert_eq!(tag_list_of(&collection, "gold"), Vec::<String>::new());
}

fn set_repo_fact_flag(repo: &Repo, flag: Option<&str>) {
	let mut cleared = read(repo, "gold/progress.toml")
		.lines()
		.filter(|line| !line.starts_with("flag = "))
		.collect::<Vec<_>>()
		.join("\n");
	cleared.push('\n');
	let text = flag.map_or_else(
		|| cleared.clone(),
		|color| cleared.replacen("[fact]\n", &format!("[fact]\nflag = \"{color}\"\n"), 1),
	);
	set_repo_progress(repo, "gold", &text);
}

fn flag_phone_fact(collection: &FakeCollection, flag: Option<Flag>) -> u64 {
	let card = card_of(collection, "gold", 0);
	collection.flag_card(card, flag);
	card
}

#[test]
fn phone_flag_writes_repo_flag() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let card = flag_phone_fact(&collection, Some(Flag::Red));

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			flagged: vec![Flagged {
				id: "gold".to_owned(),
				card: "fact".to_owned(),
				flag: Flag::Red,
			}],
			..Report::default()
		}
	);
	assert!(read(&repo, "gold/progress.toml").starts_with("[fact]\nflag = \"red\"\n"));
	assert!(state_row(&repo, "gold").ends_with("\tfact:red"));
	assert_eq!(collection.flag_of(card), Some(Flag::Red));
}

#[test]
fn repo_flag_removal_clears_anki_flag() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let card = flag_phone_fact(&collection, Some(Flag::Red));
	let _second = run_on(&repo, &collection).unwrap();
	set_repo_fact_flag(&repo, None);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(collection.flag_of(card), None);
	assert!(!read(&repo, "gold/progress.toml").contains("flag"));
	assert!(state_row(&repo, "gold").ends_with("\tfalse\t"));
}

#[test]
fn review_after_repo_removal_keeps_flag_cleared() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let card = flag_phone_fact(&collection, Some(Flag::Red));
	let _second = run_on(&repo, &collection).unwrap();
	set_repo_fact_flag(&repo, None);
	let _third = run_on(&repo, &collection).unwrap();
	collection.set_card_state(card, false, 3, 0);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(collection.flag_of(card), None);
	assert!(!read(&repo, "gold/progress.toml").contains("flag"));
	assert!(state_row(&repo, "gold").ends_with("\tfalse\t"));
}

#[test]
fn review_before_the_sync_that_pushes_removal_keeps_flag_cleared() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let card = flag_phone_fact(&collection, Some(Flag::Red));
	let _second = run_on(&repo, &collection).unwrap();
	set_repo_fact_flag(&repo, None);
	collection.set_card_state(card, false, 3, 0);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(collection.flag_of(card), None);
	assert!(!read(&repo, "gold/progress.toml").contains("flag"));
	assert!(state_row(&repo, "gold").ends_with("\tfalse\t"));
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
}

#[test]
fn repo_flag_added_sets_anki_flag() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	set_repo_fact_flag(&repo, Some("purple"));

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			flagged: vec![Flagged {
				id: "gold".to_owned(),
				card: "fact".to_owned(),
				flag: Flag::Purple,
			}],
			..Report::default()
		}
	);
	assert_eq!(
		collection.flag_of(card_of(&collection, "gold", 0)),
		Some(Flag::Purple)
	);
	assert!(read(&repo, "gold/progress.toml").starts_with("[fact]\nflag = \"purple\"\n"));
	assert!(state_row(&repo, "gold").ends_with("\tfact:purple"));
}

#[test]
fn flag_change_then_quiet_run() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	set_repo_fact_flag(&repo, Some("green"));
	let _second = run_on(&repo, &collection).unwrap();
	let before = snapshot(&repo);

	let third = run_on(&repo, &collection).unwrap();

	assert_eq!(
		third,
		Report {
			flagged: vec![Flagged {
				id: "gold".to_owned(),
				card: "fact".to_owned(),
				flag: Flag::Green,
			}],
			..Report::default()
		}
	);
	assert_eq!(snapshot(&repo), before);
}

#[test]
fn flag_push_keeps_note_mod() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let modified = note_of(&collection, "gold").modified;
	set_repo_fact_flag(&repo, Some("orange"));
	let _second = run_on(&repo, &collection).unwrap();

	let third = run_on(&repo, &collection).unwrap();

	assert_eq!(note_of(&collection, "gold").modified, modified);
	assert_eq!(
		third,
		Report {
			flagged: vec![Flagged {
				id: "gold".to_owned(),
				card: "fact".to_owned(),
				flag: Flag::Orange,
			}],
			..Report::default()
		}
	);
}

#[test]
fn both_changed_flag_anki_wins() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let card = flag_phone_fact(&collection, Some(Flag::Red));
	let _second = run_on(&repo, &collection).unwrap();
	set_repo_fact_flag(&repo, Some("green"));
	let _flagged = flag_phone_fact(&collection, Some(Flag::Blue));

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			flagged: vec![Flagged {
				id: "gold".to_owned(),
				card: "fact".to_owned(),
				flag: Flag::Blue,
			}],
			..Report::default()
		}
	);
	assert_eq!(collection.flag_of(card), Some(Flag::Blue));
	assert!(read(&repo, "gold/progress.toml").starts_with("[fact]\nflag = \"blue\"\n"));
	assert!(state_row(&repo, "gold").ends_with("\tfact:blue"));
}

#[test]
fn bad_flag_in_progress_names_its_path() {
	let repo = repo();
	set_repo_progress(&repo, "gold", "[fact]\nflag = \"crimson\"\n");
	let collection = FakeCollection::new();

	let error = run_on(&repo, &collection).unwrap_err();

	assert_eq!(
		error.to_string(),
		"gold/progress.toml: flag \"crimson\" in [fact] is not a flag color"
	);
	assert_eq!(collection.sync_count(), 0);
	assert!(repo.store.read("sync.tsv").unwrap().is_none());
}

#[test]
fn bad_flag_after_repo_edit_pushes_nothing() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let edited = item_text("gold", "Gold", "Au", 79).replace("hook of Au", "Shiny");
	fs::write(repo.root.join("gold/item.toml"), edited).unwrap();
	set_repo_fact_flag(&repo, Some("crimson"));

	let error = run_on(&repo, &collection).unwrap_err();

	assert!(error.to_string().starts_with("gold/progress.toml: "));
	assert_eq!(note_of(&collection, "gold").field["hook"], "hook of Au");
}

#[test]
fn failed_flag_push_is_reported() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	set_repo_fact_flag(&repo, Some("red"));
	collection.fail_call("set_card_flag", 0);

	assert!(fails(&repo, &collection));
}

#[test]
fn sets_position_of_new_cards_only() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	for ord in 0..3 {
		assert_eq!(
			collection.position(card_of(&collection, "gold", ord)),
			Some(0)
		);
		assert_eq!(
			collection.position(card_of(&collection, "iron", ord)),
			Some(1)
		);
	}
	let reviewed = card_of(&collection, "gold", 0);
	collection.set_card_state(reviewed, false, 5, 0);
	collection.set_new_position(reviewed, 99).unwrap();
	collection
		.set_new_position(card_of(&collection, "gold", 1), 99)
		.unwrap();

	let _second = run_on(&repo, &collection).unwrap();

	assert_eq!(collection.position(reviewed), Some(99));
	assert_eq!(
		collection.position(card_of(&collection, "gold", 1)),
		Some(0)
	);
}

#[test]
fn missing_rank_file_orders_every_item_unranked() {
	let repo = repo();
	repo.store.remove("rank.tsv").unwrap();
	let collection = FakeCollection::new();

	let _report = run_on(&repo, &collection).unwrap();

	let mut position_list = [
		collection.position(card_of(&collection, "gold", 0)),
		collection.position(card_of(&collection, "iron", 0)),
	];
	position_list.sort_unstable();
	assert_eq!(position_list, [Some(0), Some(1)]);
}

#[test]
fn invalid_progress_file_names_its_path() {
	let repo = repo();
	set_repo_progress(&repo, "gold", "mastered = [");
	let collection = FakeCollection::new();

	let error = run_on(&repo, &collection).unwrap_err();

	assert!(error.to_string().starts_with("gold/progress.toml: "));
}

#[test]
fn unwritable_progress_file_is_store_error() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let path = repo.root.join("gold/progress.toml");
	set_repo_progress(&repo, "gold", "mastered = 2026-11-01\n");

	assert!(with_mode(&path, 0o444, || {
		matches!(run_on(&repo, &collection), Err(Error::Store(_)))
	}));
}

#[test]
fn progress_phase_anki_failures_are_reported() {
	for (action, skip, mastered) in [
		("cards_info", 0, false),
		("reviews_of_cards", 0, false),
		("set_new_position", 0, false),
		("add_tags", 0, true),
		("notes_info", 2, false),
		("find_notes", 1, false),
		("notes_info", 2, true),
	] {
		let repo = repo();
		let collection = FakeCollection::new();
		if mastered {
			let _first = run_on(&repo, &collection).unwrap();
			set_repo_progress(&repo, "gold", "mastered = 2026-11-01\n");
		}
		collection.fail_call(action, skip);

		assert!(fails(&repo, &collection), "{action} {skip}");
	}
}

#[test]
fn failed_tag_removal_is_reported() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let gold = note_of(&collection, "gold");
	collection.add_tags(&[gold.note_id], "mastered").unwrap();
	let _second = run_on(&repo, &collection).unwrap();
	set_repo_progress(&repo, "gold", "");
	collection.fail_call("remove_tags", 0);

	assert!(fails(&repo, &collection));
}

#[test]
fn unreadable_progress_file_is_store_error() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let path = repo.root.join("gold/progress.toml");

	assert!(with_mode(&path, 0o000, || {
		matches!(run_on(&repo, &collection), Err(Error::Store(_)))
	}));
}

#[test]
fn review_before_year_one_fails_naming_the_progress_file() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	collection.seed_reviews(
		card_of(&collection, "gold", 0),
		vec![Review {
			ease: 3,
			interval: 1,
			time_ms: -70_000_000_000_000,
		}],
	);

	let error = run_on(&repo, &collection).unwrap_err();

	assert!(error.to_string().starts_with("gold/progress.toml: "));
}

#[test]
fn quiet_run_does_not_reposition_cards() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	collection.fail_call("set_new_position", 0);

	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
}

#[test]
fn mastered_inside_card_table_is_error() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let text = "[fact]\nmastered = 2026-12-01\n";
	set_repo_progress(&repo, "gold", text);

	let error = run_on(&repo, &collection).unwrap_err();

	assert_eq!(
		error.to_string(),
		"gold/progress.toml: mastered must be above the first [table]"
	);
	assert_eq!(read(&repo, "gold/progress.toml"), text);
}

#[test]
fn flag_above_first_table_stops_before_anki() {
	let repo = repo();
	let text = "flag = \"red\"\n\n[fact]\nreviews = 0\n";
	set_repo_progress(&repo, "gold", text);
	let collection = FakeCollection::new();

	let error = run_on(&repo, &collection).unwrap_err();

	assert_eq!(
		error.to_string(),
		"gold/progress.toml: flag belongs in a card table, not above the first [table]"
	);
	assert_eq!(collection.sync_count(), 0);
	assert_eq!(read(&repo, "gold/progress.toml"), text);
}

#[test]
fn dirty_tree_stops_before_anki() {
	let repo = repo();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	runner.respond(
		"git status --porcelain --untracked-files=all -- chemistry anki",
		Output {
			success: true,
			stdout: " M chemistry/gold/item.toml\n".to_owned(),
			stderr: String::new(),
		},
	);
	let clock = clock();
	fs::write(repo.root.join("gold/item.toml"), "not toml [").unwrap();
	let before = read(&repo, "gold/item.toml");

	let result = run(&World {
		clock: &clock,
		collection: &collection,
		desktop: &FakeDesktopFile::new(),
		repo_root: &repo.workspace,
		runner: &runner,
		setting_store: &repo.setting_store,
		subject_list: &[&Chemistry],
	});

	assert_eq!(
		result.unwrap_err(),
		Error::Dirty {
			dir_list: id_list(&["chemistry", "anki"]),
			line_list: id_list(&[" M chemistry/gold/item.toml"]),
		}
	);
	assert_eq!(collection.sync_count(), 0);
	assert_eq!(read(&repo, "gold/item.toml"), before);
	assert!(!repo.root.join("sync.tsv").exists());
}

#[test]
fn invalid_utf8_progress_file_fails_untouched() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let path = repo.root.join("gold/progress.toml");
	let bytes = b"mastered = 2026-11-01 # \xe9t\xe9\n".to_vec();
	fs::write(&path, &bytes).unwrap();

	let outcome = run_on(&repo, &collection);

	assert_eq!(
		outcome,
		Err(Error::Store(store::Error::Decode { path: path.clone() }))
	);
	assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[test]
fn phone_emptied_hook_is_restored_not_pulled() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let item_before = read(&repo, "gold/item.toml");
	edit_note(&collection, "gold", "hook", "");

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(read(&repo, "gold/item.toml"), item_before);
	let restored = run_on(&repo, &collection).unwrap();
	assert_eq!(
		restored,
		Report {
			pushed: id_list(&["gold"]),
			..Report::default()
		}
	);
	assert_eq!(note_of(&collection, "gold").field["hook"], "hook of Au");
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
}

#[test]
fn invalid_progress_file_stops_before_anki() {
	let repo = repo();
	set_repo_progress(&repo, "gold", "mastered = 29-11-2026\n");
	let collection = FakeCollection::new();

	let error = run_on(&repo, &collection).unwrap_err();

	assert!(error.to_string().starts_with("gold/progress.toml: "));
	assert_eq!(collection.sync_count(), 0);
	assert!(repo.store.read("sync.tsv").unwrap().is_none());
}

#[test]
fn failure_after_push_keeps_recorded_mod() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let first_edit = item_text("iron", "Iron", "Fe", 26).replace("hook of Fe", "First");
	fs::write(repo.root.join("iron/item.toml"), first_edit).unwrap();
	collection.fail_call("cards_info", 0);
	assert!(fails(&repo, &collection));
	let second_edit = item_text("iron", "Iron", "Fe", 26).replace("hook of Fe", "Second");
	fs::write(repo.root.join("iron/item.toml"), &second_edit).unwrap();
	collection.fail_call("none", 0);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pushed: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert_eq!(read(&repo, "iron/item.toml"), second_edit);
	assert_eq!(note_of(&collection, "iron").field["hook"], "Second");
}

#[test]
fn both_changed_writes_anki_then_pushes_kept_repo_text() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let state_before = read(&repo, "sync.tsv");
	let repo_edit = item_text("iron", "Iron", "Fe", 26).replace("hook of Fe", "Repo text");
	fs::write(repo.root.join("iron/item.toml"), &repo_edit).unwrap();
	edit_note(&collection, "iron", "hook", "Phone text");

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pulled: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert!(read(&repo, "iron/item.toml").contains("hook = \"Phone text\""));
	assert_ne!(read(&repo, "sync.tsv"), state_before);
	fs::write(repo.root.join("iron/item.toml"), &repo_edit).unwrap();
	let kept = run_on(&repo, &collection).unwrap();
	assert_eq!(
		kept,
		Report {
			pushed: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert_eq!(note_of(&collection, "iron").field["hook"], "Repo text");
	assert_eq!(read(&repo, "iron/item.toml"), repo_edit);
}

#[test]
fn failed_final_sync_still_reports() {
	let repo = repo();
	let collection = FakeCollection::new();
	collection.fail_call("sync", 1);

	let synced = synced_on(&repo, &collection).unwrap();

	assert_eq!(
		synced.report,
		Report {
			created: id_list(&["gold", "iron"]),
			..Report::default()
		}
	);
	assert!(matches!(synced.outcome, Err(Error::Anki(_))));
	assert!(read(&repo, "sync.tsv").contains("gold\t"));
}

#[test]
fn second_run_does_not_update_model() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();

	let _second = run_on(&repo, &collection).unwrap();

	assert_eq!(collection.update_model_count(), 0);
}

#[test]
fn changed_css_updates_model() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	fs::write(repo.root.join("card/style.css"), "new css").unwrap();

	let _second = run_on(&repo, &collection).unwrap();

	assert_eq!(collection.update_model_count(), 1);
	assert_eq!(
		collection.css_of("learn-chemistry").unwrap(),
		"new css\nhead\ntable\ntype"
	);
}

#[test]
fn removed_template_fails_naming_it() {
	let repo = repo();
	let collection = FakeCollection::new();
	let mut old_model = Chemistry.model(&repo.store).unwrap();
	drop(old_model.template_list.remove(0));
	collection.create_model(&old_model).unwrap();

	let error = run_on(&repo, &collection).unwrap_err();

	assert_eq!(
		error.to_string(),
		"note type card templates differ: expected [fact, picture_1, picture_2, picture_3, picture_4, picture_5, picture_6, table, symbol, name, number], found [picture_1, picture_2, picture_3, picture_4, picture_5, picture_6, table, symbol, name, number]; see learn sync --help, \"Note type changed\""
	);
	assert_eq!(collection.update_model_count(), 0);
}

fn stale_collection(repo: &Repo) -> FakeCollection {
	let collection = FakeCollection::new();
	let mut old_model = Chemistry.model(&repo.store).unwrap();
	drop(old_model.template_list.pop());
	drop(old_model.field_list.pop());
	collection.create_model(&old_model).unwrap();
	collection
}

#[test]
fn run_uploads_after_append() {
	let repo = repo();
	let collection = stale_collection(&repo);

	let synced = synced_on(&repo, &collection).unwrap();

	assert_eq!(synced.outcome, Ok(()));
	assert!(synced.report.note_type_uploaded);
	assert_eq!(collection.upload_count(), 1);
	assert_eq!(collection.sync_count(), 1);
	assert_eq!(synced.report.created, id_list(&["gold", "iron"]));
}

#[test]
fn early_upload_is_reported_when_a_later_subject_fails() {
	let repo = repo();
	let collection = stale_collection(&repo);
	collection.fail_call("sync_with_upload", 0);
	let _first = synced_on(&repo, &collection).unwrap();
	collection.fail_call("never_called", 0);
	fs::create_dir_all(repo.workspace.join("beta/one")).unwrap();
	fs::write(repo.workspace.join("beta/one/item.toml"), "").unwrap();

	let synced = run_chemistry_then_failing_beta(&repo, &collection).unwrap();

	assert!(synced.outcome.is_err());
	assert!(synced.report.note_type_uploaded);
}

#[test]
fn pending_schema_change_uploads_on_next_run() {
	let repo = repo();
	let collection = stale_collection(&repo);
	collection.fail_call("sync_with_upload", 0);
	let first = synced_on(&repo, &collection).unwrap();
	assert!(matches!(first.outcome, Err(Error::Anki(_))));
	assert!(!first.report.note_type_uploaded);
	collection.fail_call("never_called", 0);

	let second = synced_on(&repo, &collection).unwrap();

	assert_eq!(second.outcome, Ok(()));
	assert!(second.report.note_type_uploaded);
	assert_eq!(collection.upload_count(), 1);
	assert_eq!(collection.sync_count(), 2);
	assert_eq!(collection.has_unsynced_schema_change(), Ok(false));
}

#[test]
fn full_sync_needed_without_local_schema_change_still_fails() {
	let repo = repo();
	let collection = FakeCollection::new();
	collection.require_full_sync();

	let error = run_on(&repo, &collection).unwrap_err();

	assert!(matches!(error, Error::Anki(AnkiError::FullSyncNeeded(_))));
	assert_eq!(collection.upload_count(), 0);
}

#[test]
fn schema_check_failure_after_full_sync_needed_is_reported() {
	let repo = repo();
	let collection = FakeCollection::new();
	collection.require_full_sync();
	collection.fail_call("has_unsynced_schema_change", 0);

	let error = run_on(&repo, &collection).unwrap_err();

	assert_eq!(
		error,
		Error::Anki(AnkiError::Anki(
			"fake collection: forced failure of has_unsynced_schema_change".to_owned()
		))
	);
}

#[test]
fn pending_upload_failure_stops_the_run() {
	let repo = repo();
	let collection = stale_collection(&repo);
	collection.fail_call("sync_with_upload", 0);
	let _first = synced_on(&repo, &collection).unwrap();

	let error = synced_on(&repo, &collection).unwrap_err();

	assert!(matches!(error, Error::Anki(_)));
	assert_eq!(collection.upload_count(), 0);
}

#[test]
fn run_without_change_never_uploads() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();

	let second = synced_on(&repo, &collection).unwrap();

	assert!(!second.report.note_type_uploaded);
	assert_eq!(collection.upload_count(), 0);
}

#[test]
fn run_after_append_is_quiet() {
	let repo = repo();
	let collection = stale_collection(&repo);
	let _first = run_on(&repo, &collection).unwrap();

	let second = synced_on(&repo, &collection).unwrap();

	assert!(!second.report.note_type_uploaded);
	assert_eq!(collection.upload_count(), 1);
}

#[test]
fn failed_upload_is_final_sync_error_and_not_reported_done() {
	let repo = repo();
	let collection = stale_collection(&repo);
	collection.fail_call("sync_with_upload", 0);

	let synced = synced_on(&repo, &collection).unwrap();

	assert!(matches!(synced.outcome, Err(Error::Anki(_))));
	assert!(!synced.report.note_type_uploaded);
	assert_eq!(collection.upload_count(), 0);
}

fn state_row(repo: &Repo, id: &str) -> String {
	read(repo, "sync.tsv")
		.lines()
		.find(|line| line.starts_with(&format!("{id}\t")))
		.unwrap()
		.to_owned()
}

#[test]
fn bridge_down_after_push_keeps_recorded_mod() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let first_edit = item_text("iron", "Iron", "Fe", 26).replace("hook of Fe", "First");
	fs::write(repo.root.join("iron/item.toml"), first_edit).unwrap();
	collection.bridge_down_after("notes_info", 1);

	assert_eq!(
		run_on(&repo, &collection),
		Err(Error::Anki(AnkiError::Bridge(
			FakeCollection::BRIDGE_DOWN.to_owned()
		)))
	);
	collection.set_bridge_up();
	let second_edit = item_text("iron", "Iron", "Fe", 26).replace("hook of Fe", "Second");
	fs::write(repo.root.join("iron/item.toml"), &second_edit).unwrap();

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pushed: id_list(&["iron"]),
			..Report::default()
		}
	);
	assert_eq!(read(&repo, "iron/item.toml"), second_edit);
	assert_eq!(note_of(&collection, "iron").field["hook"], "Second");
}

#[test]
fn failure_inside_apply_keeps_rows_of_unreached_items() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let iron_row = state_row(&repo, "iron");
	for (id, name, symbol, number) in [("gold", "Gold", "Au", 79), ("iron", "Iron", "Fe", 26)] {
		let edited =
			item_text(id, name, symbol, number).replace(&format!("hook of {symbol}"), "Edited");
		fs::write(repo.root.join(id).join("item.toml"), edited).unwrap();
	}
	collection.fail_call("update_note_fields", 1);

	assert!(fails(&repo, &collection));

	let gold = note_of(&collection, "gold");
	assert_eq!(gold.field["hook"], "Edited");
	assert_eq!(
		state_row(&repo, "gold"),
		format!("gold\t{}\tfalse\t", gold.modified)
	);
	assert_eq!(state_row(&repo, "iron"), iron_row);
}

fn iron_with_second_picture(repo: &Repo) {
	let with_second = format!(
		"{}\n[[picture]]\nauthor = \"A\"\ncaption = \"Bar\"\nfile = \"picture-2.jpg\"\nkind = \"use\"\nlicense = \"CC0\"\nslot = 2\nsource = \"https://example.org/j\"\n",
		item_text("iron", "Iron", "Fe", 26)
	);
	fs::write(repo.root.join("iron/item.toml"), with_second).unwrap();
	fs::write(repo.root.join("iron/picture-2.jpg"), "bar").unwrap();
}

fn drop_second_picture(repo: &Repo) {
	fs::write(
		repo.root.join("iron/item.toml"),
		item_text("iron", "Iron", "Fe", 26),
	)
	.unwrap();
	fs::remove_file(repo.root.join("iron/picture-2.jpg")).unwrap();
}

fn emptied_iron() -> Vec<(String, u8)> {
	vec![("iron".to_owned(), 2)]
}

#[test]
fn emptied_picture_reported_until_card_deleted() {
	let repo = repo();
	let collection = FakeCollection::new();
	iron_with_second_picture(&repo);
	let _first = run_on(&repo, &collection).unwrap();
	assert_eq!(
		note_of(&collection, "iron").field["picture_2"],
		"<img src=\"learn-chemistry-iron-2.jpg\">"
	);
	drop_second_picture(&repo);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			pushed: id_list(&["iron"]),
			emptied: emptied_iron(),
			..Report::default()
		}
	);
	let iron = note_of(&collection, "iron");
	assert_eq!(iron.field["picture_2"], "");
	assert_eq!(iron.field["caption_2"], "");
	assert_eq!(
		run_on(&repo, &collection).unwrap(),
		Report {
			emptied: emptied_iron(),
			..Report::default()
		}
	);
	assert!(read(&repo, "iron/progress.toml").contains("[picture_2]"));
	collection.empty_cards();
	assert_eq!(run_on(&repo, &collection).unwrap(), Report::default());
	assert!(!read(&repo, "iron/progress.toml").contains("[picture_2]"));
}

#[test]
fn emptied_picture_reported_after_failed_run() {
	let repo = repo();
	let collection = FakeCollection::new();
	iron_with_second_picture(&repo);
	let _first = run_on(&repo, &collection).unwrap();
	drop_second_picture(&repo);
	collection.fail_call("cards_info", 0);
	assert!(fails(&repo, &collection));
	collection.fail_call("none", 0);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report,
		Report {
			emptied: emptied_iron(),
			..Report::default()
		}
	);
}

#[test]
fn picture_card_appears_only_for_filled_slot() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();

	let ord_list: Vec<u32> = collection
		.cards_info(&note_of(&collection, "iron").card_list)
		.unwrap()
		.iter()
		.map(|card| card.ord)
		.collect();

	assert_eq!(ord_list, [0, 1, 7, 8, 9, 10]);
}

#[test]
fn item_without_picture_syncs() {
	let repo = repo();
	let bare = item_text("iron", "Iron", "Fe", 26);
	let (head, _picture) = bare.split_once("\n[[picture]]").unwrap();
	fs::write(repo.root.join("iron/item.toml"), head).unwrap();
	fs::remove_file(repo.root.join("iron/picture-1.jpg")).unwrap();
	let collection = FakeCollection::new();
	collection
		.store_media_file("learn-chemistry-gold-1.jpg", b"gold")
		.unwrap();
	collection.fail_call("store_media_file", 0);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report.created, id_list(&["gold", "iron"]));
	let iron = note_of(&collection, "iron");
	for slot in SLOT_LIST {
		for name in ["picture", "picture_kind", "caption"] {
			let key = format!("{name}_{slot}");
			assert_eq!(iron.field[&key], "", "{key}");
		}
	}
}

fn scheduling_setting(value: Value) -> SettingMap {
	SettingMap::from([(
		"collection/scheduling".to_owned(),
		BTreeMap::from([("learn_ahead".to_owned(), value)]),
	)])
}

#[test]
fn run_writes_anki_dir_from_anki() {
	let repo = repo();
	let collection = FakeCollection::new();
	collection.seed_settings(scheduling_setting(json!(20_i32)));

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		repo.setting_store
			.read_text("anki/collection/scheduling.toml")
			.unwrap(),
		Some("learn_ahead = 20\n".to_owned())
	);
	assert!(report.setting_written);
}

#[test]
fn marker_left_stops_before_sync() {
	let repo = repo();
	let collection = FakeCollection::new();
	repo.setting_store
		.write(
			"anki/collection/scheduling.toml",
			b"<<<<<<< repo\nlearn_ahead = 2\n=======\nlearn_ahead = 3\n>>>>>>> anki\n",
		)
		.unwrap();

	let result = run_on(&repo, &collection);

	assert_eq!(
		result,
		Err(Error::Setting(setting::Error::Conflict(
			"anki/collection/scheduling.toml".to_owned()
		)))
	);
	assert_eq!(collection.sync_count(), 0);
	assert!(!repo.root.join("sync.tsv").exists());
}

#[test]
fn conflict_written_and_reported_rest_of_run_done() {
	let repo = repo();
	repo.setting_store
		.write("anki/collection/scheduling.toml", b"learn_ahead = 2\n")
		.unwrap();
	save_base(
		&repo.setting_store,
		&Base {
			last_fit: None,
			setting: scheduling_setting(json!(1_i32)),
		},
	)
	.unwrap();
	let collection = FakeCollection::new();
	collection.seed_settings(scheduling_setting(json!(3_i32)));

	let synced = synced_on(&repo, &collection).unwrap();

	assert_eq!(synced.outcome, Ok(()));
	assert_eq!(synced.report.created, id_list(&["gold", "iron"]));
	assert_eq!(
		synced.report.setting_conflict,
		[SettingKey {
			key: "learn_ahead".to_owned(),
			path: "collection/scheduling".to_owned()
		}]
	);
	assert_eq!(collection.sync_count(), 2);
	assert!(
		repo.setting_store
			.read_text("anki/collection/scheduling.toml")
			.unwrap()
			.unwrap()
			.contains("<<<<<<< repo")
	);
}

#[test]
fn failed_setting_apply_keeps_old_base() {
	let repo = repo();
	repo.setting_store
		.write("anki/collection/scheduling.toml", b"learn_ahead = 2\n")
		.unwrap();
	save_base(
		&repo.setting_store,
		&Base {
			last_fit: None,
			setting: scheduling_setting(json!(1_i32)),
		},
	)
	.unwrap();
	let before = repo.setting_store.read_text("anki/synced.toml").unwrap();
	let collection = FakeCollection::new();
	collection.seed_settings(scheduling_setting(json!(1_i32)));
	collection.fail_call("set_settings", 0);

	let result = run_on(&repo, &collection);

	assert!(matches!(result, Err(Error::Anki(_))));
	assert_eq!(
		repo.setting_store.read_text("anki/synced.toml").unwrap(),
		before
	);
	assert!(!repo.root.join("sync.tsv").exists());
}

fn fsrs_on_setting() -> SettingMap {
	SettingMap::from([
		(
			"collection/scheduling".to_owned(),
			BTreeMap::from([("fsrs".to_owned(), json!(true))]),
		),
		(
			"deck/chemistry/fsrs".to_owned(),
			BTreeMap::from([("weight".to_owned(), json!([]))]),
		),
	])
}

#[test]
fn run_optimizes_fsrs_when_due() {
	let repo = repo();
	let collection = FakeCollection::new();
	collection.seed_settings(fsrs_on_setting());
	collection.seed_fsrs_fit(vec![0.5_f64, 1.5_f64]);

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(report.fsrs, [(Chemistry.name(), FsrsOutcome::Optimized)]);
	assert_eq!(
		load_base(&repo.setting_store).unwrap().last_fit,
		Some(date(2026, 11, 29))
	);
	assert_eq!(
		repo.setting_store
			.read_text("anki/deck/chemistry/fsrs.toml")
			.unwrap(),
		Some("weight = [0.5, 1.5]\n".to_owned())
	);
}

#[test]
fn run_reads_optimize_interval_from_learn_toml() {
	let repo = repo();
	repo.setting_store
		.write(
			LEARN_FILE,
			b"desktop_profile = \"p\"\noptimize_every_days = 7\n",
		)
		.unwrap();
	save_base(
		&repo.setting_store,
		&Base {
			last_fit: Some(date(2026, 11, 22)),
			setting: fsrs_on_setting(),
		},
	)
	.unwrap();
	let collection = FakeCollection::new();
	collection.seed_settings(fsrs_on_setting());

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(
		report.fsrs,
		[(Chemistry.name(), FsrsOutcome::TooFewReviews)]
	);
}

#[test]
fn run_writes_the_onigiri_settings_file_to_the_repo() {
	let repo = repo();
	let collection = FakeCollection::new();
	let desktop =
		FakeDesktopFile::new().with_file(BTreeMap::from([("theme".to_owned(), json!("vity"))]));
	let runner = clean_runner();
	let clock = clock();

	let synced = run(&World {
		clock: &clock,
		collection: &collection,
		desktop: &desktop,
		repo_root: &repo.workspace,
		runner: &runner,
		setting_store: &repo.setting_store,
		subject_list: &[&Chemistry],
	})
	.unwrap();

	assert_eq!(synced.outcome, Ok(()));
	assert_eq!(synced.report.desktop_skip, None);
	assert_eq!(
		repo.setting_store
			.read_text("anki/desktop/onigiri.toml")
			.unwrap(),
		Some("theme = \"vity\"\n".to_owned())
	);
}

#[test]
fn bad_desktop_profile_fails_run() {
	let repo = repo();
	repo.setting_store
		.write(LEARN_FILE, b"desktop_profile = 1\n")
		.unwrap();
	let collection = FakeCollection::new();

	let result = run_on(&repo, &collection);

	assert!(
		matches!(result, Err(Error::Parse { file, message }) if file == LEARN_FILE && message.contains("desktop_profile"))
	);
}

#[test]
fn bad_learn_toml_stops_before_sync() {
	let repo = repo();
	repo.setting_store
		.write("anki/learn.toml", b"optimize_every_days = \"x\"\n")
		.unwrap();
	let collection = FakeCollection::new();

	let result = run_on(&repo, &collection);

	assert!(
		matches!(result, Err(Error::Parse { file, message }) if file == "anki/learn.toml" && message.contains("optimize_every_days"))
	);
	assert_eq!(collection.sync_count(), 0);
}

#[test]
fn run_reports_leech_every_run() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let iron = collection
		.find_notes("deck:learn::chemistry")
		.unwrap()
		.into_iter()
		.find(|note| collection.notes_info(&[*note]).unwrap()[0].field["id"] == "iron")
		.unwrap();
	collection.add_tags(&[iron], "leech").unwrap();

	let second = run_on(&repo, &collection).unwrap();
	let third = run_on(&repo, &collection).unwrap();

	assert_eq!(second.leech, id_list(&["iron"]));
	assert_eq!(third.leech, id_list(&["iron"]));
}

#[test]
fn leech_lookup_failure_fails_run() {
	let repo = repo();
	let collection = FakeCollection::new();
	collection.fail_call("find_notes", 2);

	let result = run_on(&repo, &collection);

	assert!(matches!(result, Err(Error::Anki(_))));
	assert_eq!(collection.sync_count(), 1);
}

fn run_chemistry_then_failing_beta(
	repo: &Repo,
	collection: &FakeCollection,
) -> Result<Synced, Error> {
	let beta = FakeSubject::beta().with_order(Err(subject::Error::Load("order".to_owned())));
	let runner = FakeRunner::new();
	runner.respond(
		"git status --porcelain --untracked-files=all -- chemistry beta anki",
		Output {
			success: true,
			stdout: String::new(),
			stderr: String::new(),
		},
	);
	let clock = clock();
	run(&World {
		clock: &clock,
		collection,
		desktop: &FakeDesktopFile::new(),
		repo_root: &repo.workspace,
		runner: &runner,
		setting_store: &repo.setting_store,
		subject_list: &[&Chemistry, &beta],
	})
}

#[test]
fn failing_later_subject_keeps_the_report_of_earlier_deletes() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	collection.delete_note(note_of(&collection, "iron").note_id);
	fs::create_dir_all(repo.workspace.join("beta/one")).unwrap();
	fs::write(repo.workspace.join("beta/one/item.toml"), "").unwrap();

	let synced = run_chemistry_then_failing_beta(&repo, &collection).unwrap();

	assert_eq!(
		synced.outcome,
		Err(Error::Subject(subject::Error::Load("order".to_owned())))
	);
	assert_eq!(synced.report.deleted_in_repo, ["iron"]);
	assert!(!repo.root.join("iron").exists());
}

fn alpha_beta_repo(item_list: &[(&str, &str)]) -> (tempfile::TempDir, tempfile::TempDir) {
	let directory = tempfile::tempdir().unwrap();
	for &(dir, id) in item_list {
		fs::create_dir_all(directory.path().join(dir).join(id)).unwrap();
		fs::write(directory.path().join(dir).join(id).join("item.toml"), "").unwrap();
	}
	let setting_directory = tempfile::tempdir().unwrap();
	Store::new(setting_directory.path().to_path_buf())
		.write(LEARN_FILE, DESKTOP_PROFILE)
		.unwrap();
	(directory, setting_directory)
}

fn run_alpha_beta(
	repo_root: &Path,
	setting_directory: &Path,
	collection: &FakeCollection,
) -> Result<Synced, Error> {
	let runner = FakeRunner::new();
	runner.respond(
		ALPHA_BETA_STATUS,
		Output {
			success: true,
			stdout: String::new(),
			stderr: String::new(),
		},
	);
	let clock = clock();
	run(&World {
		clock: &clock,
		collection,
		desktop: &FakeDesktopFile::new(),
		repo_root,
		runner: &runner,
		setting_store: &Store::new(setting_directory.to_path_buf()),
		subject_list: &[&FakeSubject::alpha(), &FakeSubject::beta()],
	})
}

#[test]
fn two_subjects_share_one_round_trip() {
	let (directory, setting_directory) = alpha_beta_repo(&[("alpha", "one"), ("beta", "two")]);
	let collection = FakeCollection::new();

	let synced = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();

	assert_eq!(synced.outcome, Ok(()));
	assert_eq!(
		synced.report,
		Report {
			created: id_list(&["one", "two"]),
			..Report::default()
		}
	);
	assert_eq!(collection.find_notes("deck:learn::alpha").unwrap().len(), 1);
	assert_eq!(collection.find_notes("deck:learn::beta").unwrap().len(), 1);
	assert_eq!(collection.find_notes("note:learn-alpha").unwrap().len(), 1);
	assert_eq!(collection.find_notes("note:learn-beta").unwrap().len(), 1);
	assert_eq!(collection.sync_count(), 2);
	assert!(directory.path().join("alpha/sync.tsv").is_file());
	assert!(directory.path().join("beta/sync.tsv").is_file());
}

#[test]
fn every_note_missing_in_one_subject_stops_both_untouched() {
	let (directory, setting_directory) = alpha_beta_repo(&[("alpha", "one"), ("beta", "two")]);
	let collection = FakeCollection::new();
	let _first = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();
	let beta_note = collection.find_notes("note:learn-beta").unwrap();
	collection.delete_note(beta_note[0]);
	let alpha_state = fs::read_to_string(directory.path().join("alpha/sync.tsv")).unwrap();
	let beta_state = fs::read_to_string(directory.path().join("beta/sync.tsv")).unwrap();
	let alpha_note = collection.find_notes("note:learn-alpha").unwrap();
	fs::write(directory.path().join("alpha/one/item.toml"), "edited").unwrap();

	let outcome = run_alpha_beta(directory.path(), setting_directory.path(), &collection);

	assert_eq!(
		outcome.unwrap_err(),
		Error::EveryNoteMissing("beta".to_owned())
	);
	assert!(directory.path().join("beta/two/item.toml").exists());
	assert!(directory.path().join("alpha/one/item.toml").exists());
	assert_eq!(
		fs::read_to_string(directory.path().join("alpha/sync.tsv")).unwrap(),
		alpha_state
	);
	assert_eq!(
		fs::read_to_string(directory.path().join("beta/sync.tsv")).unwrap(),
		beta_state
	);
	assert_eq!(
		collection.find_notes("note:learn-alpha").unwrap(),
		alpha_note
	);
}

#[test]
fn every_subject_keeps_its_own_state() {
	let (directory, setting_directory) = alpha_beta_repo(&[("alpha", "one"), ("beta", "two")]);
	let collection = FakeCollection::new();
	let _first = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();

	let second = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();

	assert_eq!(second.report, Report::default());
	let alpha_state = fs::read_to_string(directory.path().join("alpha/sync.tsv")).unwrap();
	let beta_state = fs::read_to_string(directory.path().join("beta/sync.tsv")).unwrap();
	assert!(alpha_state.contains("one\t") && !alpha_state.contains("two\t"));
	assert!(beta_state.contains("two\t") && !beta_state.contains("one\t"));
}

#[test]
fn missing_subject_dir_is_empty() {
	let (directory, setting_directory) = alpha_beta_repo(&[("beta", "two")]);
	let collection = FakeCollection::new();

	let synced = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();

	assert_eq!(synced.outcome, Ok(()));
	assert_eq!(
		synced.report,
		Report {
			created: id_list(&["two"]),
			..Report::default()
		}
	);
	assert!(!directory.path().join("alpha").exists());
	assert_eq!(
		collection.find_notes("note:learn-alpha").unwrap(),
		Vec::<u64>::new()
	);
}

#[test]
fn every_subject_missing_is_an_empty_run() {
	let (directory, setting_directory) = alpha_beta_repo(&[]);
	let collection = FakeCollection::new();

	let synced = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();

	assert_eq!(synced.report, Report::default());
	assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[test]
fn second_subject_failure_still_records_the_first() {
	let (directory, setting_directory) = alpha_beta_repo(&[("alpha", "one"), ("beta", "two")]);
	let collection = FakeCollection::new();
	let _first = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();
	fs::remove_file(directory.path().join("alpha/sync.tsv")).unwrap();
	fs::create_dir_all(directory.path().join("beta/three")).unwrap();
	fs::write(directory.path().join("beta/three/item.toml"), "").unwrap();
	collection.fail_call("add_note", 0);

	let synced = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();

	assert!(matches!(synced.outcome, Err(Error::Anki(_))));
	assert!(directory.path().join("alpha/sync.tsv").is_file());
}

#[test]
fn repo_media_is_pushed_in_a_two_subject_run() {
	let (directory, setting_directory) = alpha_beta_repo(&[("alpha", "one"), ("beta", "two")]);
	fs::create_dir_all(directory.path().join("anki/media")).unwrap();
	fs::write(
		directory.path().join("anki/media/_learn-judge.wasm"),
		b"wasm",
	)
	.unwrap();
	let collection = FakeCollection::new();

	let synced = run_alpha_beta(directory.path(), setting_directory.path(), &collection).unwrap();

	assert_eq!(synced.outcome, Ok(()));
	assert_eq!(
		collection.retrieve_media_file("_learn-judge.wasm").unwrap(),
		Some(b"wasm".to_vec())
	);
}

#[test]
fn repo_media_failure_fails_run_before_any_note() {
	let (directory, setting_directory) = alpha_beta_repo(&[("alpha", "one")]);
	fs::create_dir_all(directory.path().join("anki/media")).unwrap();
	fs::write(
		directory.path().join("anki/media/_learn-judge.wasm"),
		b"wasm",
	)
	.unwrap();
	let collection = FakeCollection::new();
	collection.fail_call("store_media_file", 0);

	let result = run_alpha_beta(directory.path(), setting_directory.path(), &collection);

	assert!(matches!(result, Err(Error::Anki(_))));
	assert_eq!(collection.find_notes("note:learn-alpha").unwrap().len(), 0);
}

#[test]
fn phone_flag_is_reported() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let _card = flag_phone_fact(&collection, Some(Flag::Red));

	let report = run_on(&repo, &collection).unwrap();

	assert_eq!(render_report(&report), "gold fact flagged red\n");
}

#[test]
fn failed_final_sync_prints_no_flag_line() {
	let repo = repo();
	let collection = FakeCollection::new();
	let _first = run_on(&repo, &collection).unwrap();
	let _card = flag_phone_fact(&collection, Some(Flag::Red));
	collection.fail_call("sync", 1);

	let synced = synced_on(&repo, &collection).unwrap();

	assert_eq!(synced.report.flagged.len(), 1);
	assert!(synced.outcome.is_err());
	assert_eq!(render_synced(&synced), "");
}
