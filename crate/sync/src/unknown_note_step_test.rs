extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use anki::{Collection as _, NewNote, NoteInfo};
use chemistry::Chemistry;
use item::parse_item;
use store::Store;
use test_support::FakeCollection;

use crate::error::Error;
use crate::report::{Adopted, NotAdded, Report};
use crate::state::{Seen, State};
use crate::unknown_note_step::{UnknownNoteOutcome, handle_note_list};

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	iron\telement\tIron\tFe\t26\tIron\n";

const ROOT_NAME_LIST: [&str; 5] = ["Copper", "card", "index.tsv", "iron", "tin"];

struct Repo {
	directory: tempfile::TempDir,
	store: Store,
}

fn repo() -> Repo {
	let directory = tempfile::tempdir().unwrap();
	fs::write(directory.path().join("index.tsv"), INDEX).unwrap();
	for dir in ["iron", "card", "Copper"] {
		fs::create_dir_all(directory.path().join(dir)).unwrap();
	}
	fs::write(directory.path().join("Copper/item.toml"), "").unwrap();
	fs::write(directory.path().join("tin"), "").unwrap();
	let store = Store::new(directory.path().to_path_buf());
	Repo { directory, store }
}

fn collection() -> FakeCollection {
	let collection = FakeCollection::new();
	collection
		.create_model(&anki::Model {
			css: String::new(),
			field_list: vec!["id".to_owned()],
			name: "learn-chemistry".to_owned(),
			template_list: vec![anki::Template {
				back: "{{id}}".to_owned(),
				front: "{{id}}".to_owned(),
				name: "fact".to_owned(),
			}],
		})
		.unwrap();
	collection.create_deck("learn::chemistry").unwrap();
	collection
}

fn zinc_field(id: &str) -> BTreeMap<String, String> {
	[
		("id", id),
		("kind", "element"),
		("name", "Zinc"),
		("symbol", "Zn"),
		("number", "30"),
		("hook", "Galvanised steel"),
		("picture_1", "<img src=\"phone.JPEG\">"),
		("picture_kind_1", "use"),
		("caption_1", "Roof"),
	]
	.into_iter()
	.map(|(key, value)| (key.to_owned(), value.to_owned()))
	.collect()
}

fn add(collection: &FakeCollection, field: BTreeMap<String, String>) -> NoteInfo {
	let note = collection
		.add_note(&NewNote {
			deck: "learn::chemistry".to_owned(),
			field,
			model: "learn-chemistry".to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap();
	collection.notes_info(&[note]).unwrap().remove(0)
}

fn read(repo: &Repo, path: &str) -> String {
	fs::read_to_string(repo.directory.path().join(path)).unwrap()
}

fn without_item(dir: &str) -> String {
	format!(
		"folder {dir} already exists without item.toml; if a failed adoption left it, delete it to retry"
	)
}

fn root_name_list(repo: &Repo) -> Vec<String> {
	repo.store
		.root_entry_list()
		.unwrap()
		.into_iter()
		.map(|entry| entry.name)
		.collect()
}

fn seen_of(result: UnknownNoteOutcome) -> BTreeMap<String, Seen> {
	result.outcome.unwrap();
	result.seen
}

fn zinc_adopted() -> Adopted {
	Adopted {
		id: "zinc".to_owned(),
		hint: "add sources in item.toml and the wikipedia title in index.tsv, fill every empty picture field (caption, license, source, author) or replace with learn image, and run learn rank",
	}
}

fn not_added(id: &str, reason: &str) -> NotAdded {
	NotAdded {
		id: id.to_owned(),
		reason: reason.to_owned(),
	}
}

#[test]
fn adopt_writes_item_media_index_state() {
	let repo = repo();
	let collection = collection();
	collection.store_media_file("phone.JPEG", b"roof").unwrap();
	let stale = add(&collection, zinc_field("zinc"));
	collection
		.update_note_fields(stale.note_id, &zinc_field("zinc"))
		.unwrap();
	let current = collection.notes_info(&[stale.note_id]).unwrap()[0].modified;
	let mut report = Report::default();

	let recorded = seen_of(handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&stale],
		&State::default(),
		&mut report,
	));

	assert_eq!(
		recorded,
		BTreeMap::from([(
			"zinc".to_owned(),
			Seen {
				flag: BTreeMap::new(),
				mastered: false,
				modified: current,
			}
		)])
	);
	assert_ne!(current, stale.modified);
	let item = parse_item(&read(&repo, "zinc/item.toml")).unwrap();
	assert_eq!(item.name, "Zinc");
	assert_eq!(item.picture_list[0].file, "picture-1.jpg");
	assert_eq!(
		fs::read(repo.directory.path().join("zinc/picture-1.jpg")).unwrap(),
		b"roof"
	);
	assert_eq!(
		read(&repo, "index.tsv"),
		format!("{INDEX}zinc\telement\tZinc\tZn\t30\t\n")
	);
	assert_eq!(
		report,
		Report {
			adopted: vec![zinc_adopted()],
			..Report::default()
		}
	);
}

#[test]
fn adopt_rejects_bad_or_taken_id() {
	let repo = repo();
	let collection = collection();
	collection.store_media_file("phone.JPEG", b"roof").unwrap();
	let id_list = [
		"",
		"Zinc",
		"zinc oxide",
		"zinc-",
		"zinc--oxide",
		"card",
		"copper",
		"tin",
	];
	let note_list: Vec<NoteInfo> = id_list
		.iter()
		.map(|id| add(&collection, zinc_field(id)))
		.collect();
	let note_ref_list: Vec<&NoteInfo> = note_list.iter().collect();
	let mut report = Report::default();

	let recorded = seen_of(handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&note_ref_list,
		&State::default(),
		&mut report,
	));

	assert!(recorded.is_empty());
	let kebab = "id is not kebab-case (a-z, 0-9, words joined by single -)";
	assert_eq!(
		report.not_added,
		[
			not_added(&format!("note {}", note_list[0].note_id), "no id"),
			not_added("Zinc", kebab),
			not_added("zinc oxide", kebab),
			not_added("zinc-", kebab),
			not_added("zinc--oxide", kebab),
			not_added("card", &without_item("card")),
			not_added("copper", "folder Copper already exists"),
			not_added("tin", "file tin already exists"),
		]
	);
	assert_eq!(report.adopted, Vec::<Adopted>::new());
	assert_eq!(read(&repo, "index.tsv"), INDEX);
	assert_eq!(root_name_list(&repo), ROOT_NAME_LIST);
}

#[test]
fn adopt_rejects_bad_field_or_missing_media() {
	let repo = repo();
	let collection = collection();
	let mut rock = zinc_field("rock");
	let _replaced = rock.insert("kind".to_owned(), "rock".to_owned());
	let note_list = [add(&collection, rock), add(&collection, zinc_field("zinc"))];
	let mut report = Report::default();

	let recorded = seen_of(handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note_list[0], &note_list[1]],
		&State::default(),
		&mut report,
	));

	assert!(recorded.is_empty());
	assert_eq!(
		report.not_added,
		[
			not_added("rock", "kind: unknown kind rock"),
			not_added("zinc", "picture 1 file phone.JPEG is missing in Anki"),
		]
	);
	assert_eq!(root_name_list(&repo), ROOT_NAME_LIST);
}

#[test]
fn adopt_stops_on_unreadable_index() {
	let repo = repo();
	fs::write(repo.directory.path().join("index.tsv"), "bad\n").unwrap();
	let collection = collection();
	collection.store_media_file("phone.JPEG", b"roof").unwrap();
	let note = add(&collection, zinc_field("zinc"));

	let outcome = handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note],
		&State::default(),
		&mut Report::default(),
	);

	assert_eq!(
		outcome.outcome,
		Err(Error::Subject(subject::Error::Parse {
			file: "index.tsv".to_owned(),
			message: "wrong header: bad".to_owned(),
		}))
	);
}

#[test]
fn adopt_stops_when_anki_fails() {
	let repo = repo();
	let collection = collection();
	let note = add(&collection, zinc_field("zinc"));
	collection.fail_call("retrieve_media_file", 0);

	let outcome = handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note],
		&State::default(),
		&mut Report::default(),
	);

	assert!(
		matches!(outcome.outcome, Err(Error::Anki(_))),
		"{outcome:?}"
	);
}

#[test]
fn adopt_stops_when_repo_root_is_unreadable() {
	let repo = repo();
	let root = repo.directory.path().join("file");
	fs::write(&root, "").unwrap();
	let store = Store::new(root);
	let collection = collection();
	let note = add(&collection, zinc_field("zinc"));

	let outcome = handle_note_list(
		&Chemistry,
		&collection,
		&store,
		&[&note],
		&State::default(),
		&mut Report::default(),
	);

	assert!(
		matches!(outcome.outcome, Err(Error::Store(_))),
		"{outcome:?}"
	);
}

#[test]
fn adopt_stops_when_index_is_not_a_file() {
	let repo = repo();
	fs::remove_file(repo.directory.path().join("index.tsv")).unwrap();
	fs::create_dir_all(repo.directory.path().join("index.tsv")).unwrap();
	let collection = collection();
	let note = add(&collection, zinc_field("zinc"));

	let outcome = handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note],
		&State::default(),
		&mut Report::default(),
	);

	assert!(
		matches!(
			outcome.outcome,
			Err(Error::Subject(subject::Error::Store(_)))
		),
		"{outcome:?}"
	);
}

#[test]
fn adopt_failure_leaves_no_item_and_blocks_retry_with_hint() {
	let repo = repo();
	let index_path = repo.directory.path().join("index.tsv");
	let collection = collection();
	collection.store_media_file("phone.JPEG", b"roof").unwrap();
	let note = add(&collection, zinc_field("zinc"));
	fs::set_permissions(&index_path, Permissions::from_mode(0o444)).unwrap();

	let outcome = handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note],
		&State::default(),
		&mut Report::default(),
	);

	fs::set_permissions(&index_path, Permissions::from_mode(0o644)).unwrap();
	assert!(
		matches!(outcome.outcome, Err(Error::Store(_))),
		"{outcome:?}"
	);
	assert_eq!(repo.store.item_id_list().unwrap(), ["Copper"]);
	let mut report = Report::default();
	let recorded = seen_of(handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note],
		&State::default(),
		&mut report,
	));
	assert_eq!(recorded, BTreeMap::new());
	assert_eq!(report.not_added, [not_added("zinc", &without_item("zinc"))]);
}

#[test]
fn adopt_deletes_note_removed_from_repo() {
	let repo = repo();
	let collection = collection();
	collection.store_media_file("phone.JPEG", b"roof").unwrap();
	let note = add(&collection, zinc_field("zinc"));
	let mut report = Report::default();

	let recorded = seen_of(handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note],
		&State {
			note: BTreeMap::from([(
				"zinc".to_owned(),
				Seen {
					flag: BTreeMap::new(),
					mastered: false,
					modified: 1,
				},
			)]),
		},
		&mut report,
	));

	assert_eq!(recorded, BTreeMap::new());
	assert_eq!(report.deleted_in_anki, ["zinc"]);
	assert_eq!(report.not_added, Vec::<NotAdded>::new());
	assert_eq!(collection.notes_info(&[note.note_id]).unwrap(), []);
	assert_eq!(root_name_list(&repo), ROOT_NAME_LIST);
}

#[test]
fn failed_delete_keeps_the_row_and_the_report_clean() {
	let repo = repo();
	let collection = collection();
	let note = add(&collection, zinc_field("zinc"));
	let kept = Seen {
		flag: BTreeMap::new(),
		mastered: false,
		modified: 1,
	};
	let mut report = Report::default();
	collection.fail_call("delete_notes", 0);

	let result = handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note],
		&State {
			note: BTreeMap::from([("zinc".to_owned(), kept.clone())]),
		},
		&mut report,
	);

	assert!(matches!(result.outcome, Err(Error::Anki(_))), "{result:?}");
	assert_eq!(result.seen["zinc"], kept);
	assert_eq!(report.deleted_in_anki, Vec::<String>::new());
}

fn kept_row() -> Seen {
	Seen {
		flag: BTreeMap::new(),
		mastered: false,
		modified: 1,
	}
}

fn previous_of(id_list: &[&str]) -> State {
	State {
		note: id_list
			.iter()
			.map(|id| ((*id).to_owned(), kept_row()))
			.collect(),
	}
}

#[test]
fn batch_deletes_removed_note_and_adopts_unknown_one() {
	let repo = repo();
	let collection = collection();
	collection.store_media_file("phone.JPEG", b"roof").unwrap();
	let removed = add(&collection, zinc_field("lead"));
	let unknown = add(&collection, zinc_field("zinc"));
	let mut report = Report::default();

	let recorded = seen_of(handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&removed, &unknown],
		&previous_of(&["lead"]),
		&mut report,
	));

	assert_eq!(recorded.keys().collect::<Vec<_>>(), ["zinc"]);
	assert_eq!(report.deleted_in_anki, ["lead"]);
	assert_eq!(report.adopted, [zinc_adopted()]);
	assert_eq!(collection.notes_info(&[removed.note_id]).unwrap(), []);
	assert_eq!(collection.notes_info(&[unknown.note_id]).unwrap().len(), 1);
}

#[test]
fn second_failed_delete_keeps_first_deleted_and_later_row() {
	let repo = repo();
	let collection = collection();
	let first = add(&collection, zinc_field("lead"));
	let second = add(&collection, zinc_field("zinc"));
	let third = add(&collection, zinc_field("tin"));
	let mut report = Report::default();
	collection.fail_call("delete_notes", 1);

	let result = handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&first, &second, &third],
		&previous_of(&["lead", "zinc", "tin"]),
		&mut report,
	);

	assert!(matches!(result.outcome, Err(Error::Anki(_))), "{result:?}");
	assert_eq!(result.seen.keys().collect::<Vec<_>>(), ["tin", "zinc"]);
	assert_eq!(report.deleted_in_anki, ["lead"]);
	assert_eq!(collection.notes_info(&[first.note_id]).unwrap(), []);
	assert_eq!(collection.notes_info(&[second.note_id]).unwrap().len(), 1);
}

#[test]
fn adopt_stops_when_modified_cannot_be_read() {
	let repo = repo();
	let collection = collection();
	collection.store_media_file("phone.JPEG", b"roof").unwrap();
	let note = add(&collection, zinc_field("zinc"));
	collection.fail_call("notes_info", 0);

	let outcome = handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&note],
		&State::default(),
		&mut Report::default(),
	);

	assert!(
		matches!(outcome.outcome, Err(Error::Anki(_))),
		"{outcome:?}"
	);
}

#[test]
fn failure_keeps_rows_recorded_before_it_and_removed_rows_after_it() {
	let repo = repo();
	let collection = collection();
	collection.store_media_file("phone.JPEG", b"roof").unwrap();
	let zinc = add(&collection, zinc_field("zinc"));
	let lead = add(&collection, zinc_field("lead"));
	let gone = add(&collection, zinc_field("gone"));
	let kept = Seen {
		flag: BTreeMap::new(),
		mastered: true,
		modified: 1,
	};
	let previous = State {
		note: BTreeMap::from([("gone".to_owned(), kept.clone())]),
	};
	collection.fail_call("notes_info", 1);

	let result = handle_note_list(
		&Chemistry,
		&collection,
		&repo.store,
		&[&zinc, &lead, &gone],
		&previous,
		&mut Report::default(),
	);

	assert!(matches!(result.outcome, Err(Error::Anki(_))), "{result:?}");
	assert_eq!(result.seen.keys().collect::<Vec<_>>(), ["gone", "zinc"]);
	assert_eq!(result.seen["gone"], kept);
}
