extern crate alloc;

use alloc::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use anki::{Collection as _, NewNote, SettingMap};
use jiff::civil::date;
use jiff::tz::TimeZone;
use process::Output;
use serde_json::json;
use test_support::{
	FakeAccount, FakeClock, FakeCollection, FakeDesktopFile, FakePrompt, FakeRunner, FakeTransport,
	write_card_fixture,
};

use crate::command::run;
use crate::error::Error;
use crate::optimize_help::OPTIMIZE_LONG_ABOUT;
use crate::sync_help::{SYNC_ABOUT, SYNC_LONG_ABOUT};
use crate::test_support::ClosedWriter;
use crate::world::World;

const GIT_STATUS: &str = "git status --porcelain --untracked-files=all -- chemistry geography anki";

const GEOGRAPHY_ITEM: &str =
	"id = \"france\"\nkind = \"country\"\n\n[name]\nofficial = \"France\"\n";
const GEOGRAPHY_CARD_FILE_LIST: [&str; 20] = [
	"flag_name",
	"map_name",
	"capital",
	"population",
	"name_map",
	"outline_name",
	"picture_name",
	"alpha_2",
	"alpha_2_name",
	"tld_name",
	"ioc_name",
	"script",
	"capital_name",
	"language",
	"religion",
	"currency",
	"status",
	"host",
	"host_population",
	"host_area",
];
const THUMB: &str = "https://upload.wikimedia.org/thumb/X.jpg/500px-X.jpg";

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	iron\telement\tIron\tFe\t26\tIron\n\
	gold\telement\tGold\tAu\t79\tGold\n\
	silver\telement\tSilver\tAg\t47\tSilver\n";

struct Login {
	account: FakeAccount,
	desktop: FakeDesktopFile,
	prompt: FakePrompt,
}

impl Login {
	fn idle() -> Self {
		Self {
			account: FakeAccount::new(),
			desktop: FakeDesktopFile::new(),
			prompt: FakePrompt::new(&[], &[]),
		}
	}
}

fn argument_list(text: &[&str]) -> Vec<OsString> {
	text.iter().map(OsString::from).collect()
}

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 11, 28)
			.at(0, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn repo() -> tempfile::TempDir {
	let directory = tempfile::tempdir().unwrap();
	let chemistry = directory.path().join("chemistry");
	fs::create_dir_all(&chemistry).unwrap();
	fs::write(chemistry.join("index.tsv"), INDEX).unwrap();
	directory
}

fn world<'world>(
	directory: &tempfile::TempDir,
	transport: &'world FakeTransport,
	clock: &'world FakeClock,
	collection: &'world FakeCollection,
	runner: &'world FakeRunner,
	login: &'world Login,
) -> World<'world> {
	World {
		account: &login.account,
		desktop: &login.desktop,
		prompt: &login.prompt,
		transport,
		clock,
		collection,
		runner,
		root: directory.path().to_path_buf(),
		source_transport: transport,
	}
}

#[test]
fn unknown_command_is_error() {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(argument_list(&["learn", "fly"]), &world, &mut Vec::new());

	assert!(result.unwrap_err().to_string().contains("fly"));
}

#[test]
fn help_lists_commands() {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	run(argument_list(&["learn", "--help"]), &world, &mut out).unwrap();

	assert!(String::from_utf8(out).unwrap().contains("rank"));
}

#[test]
fn rank_runs_the_rank_command() {
	let directory = tempfile::tempdir().unwrap();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(argument_list(&["learn", "rank"]), &world, &mut Vec::new());

	assert!(
		result
			.unwrap_err()
			.to_string()
			.contains("chemistry/index.tsv")
	);
}

#[test]
fn closed_writer_flushes() {
	ClosedWriter.flush().unwrap();
}

fn fake_with_image() -> FakeTransport {
	let fake = FakeTransport::new();
	fake.respond(
		&picture::info_url("File:X.jpg"),
		Ok(format!(
			r#"{{"query":{{"pages":[{{"imageinfo":[{{"url":"u","mime":"image/png","width":500,"height":500,"thumbwidth":500,"thumburl":"{THUMB}","descriptionurl":"https://d","extmetadata":{{"Artist":{{"value":"A"}},"LicenseShortName":{{"value":"CC0"}}}}}}]}}]}}}}"#
		)
		.into_bytes()),
	);
	fake.respond(THUMB, Ok(vec![7]));
	fake
}

fn fake_with_bad_png() -> FakeTransport {
	let thumb = THUMB.replace(".jpg", ".png");
	let fake = FakeTransport::new();
	fake.respond(
		&picture::info_url("File:X.jpg"),
		Ok(format!(
			r#"{{"query":{{"pages":[{{"imageinfo":[{{"url":"u","mime":"image/png","width":500,"height":500,"thumbwidth":500,"thumburl":"{thumb}","descriptionurl":"https://d","extmetadata":{{"Artist":{{"value":"A"}},"LicenseShortName":{{"value":"CC0"}}}}}}]}}]}}}}"#
		)
		.into_bytes()),
	);
	fake.respond(&thumb, Ok(vec![7]));
	fake
}

fn add_iron(directory: &tempfile::TempDir) -> PathBuf {
	let item_dir = directory.path().join("chemistry/iron");
	fs::create_dir_all(&item_dir).unwrap();
	fs::write(
		item_dir.join("item.toml"),
		"id = \"iron\"\nkind = \"element\"\nname = \"Iron\"\n",
	)
	.unwrap();
	item_dir
}

fn image_arguments() -> Vec<OsString> {
	argument_list(&["learn", "image", "iron", "2", "use", "File:X.jpg"])
}

#[test]
fn image_takes_slot_and_kind() {
	let directory = repo();
	let item_dir = add_iron(&directory);
	let fake = fake_with_image();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	run(image_arguments(), &world, &mut out).unwrap();

	assert_eq!(
		String::from_utf8(out).unwrap(),
		"saved iron/picture-2.jpg by A\n"
	);
	assert_eq!(fs::read(item_dir.join("picture-2.jpg")).unwrap(), vec![7]);
	let text = fs::read_to_string(item_dir.join("item.toml")).unwrap();
	assert!(text.contains("[[picture]]\nslot = 2\nkind = \"use\"\nfile = \"picture-2.jpg\""));
	assert!(text.contains("author = \"A\""));
}

#[test]
fn image_compact_failure_is_error() {
	let directory = repo();
	let _item_dir = add_iron(&directory);
	let fake = fake_with_bad_png();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(image_arguments(), &world, &mut Vec::new());

	assert!(result.unwrap_err().to_string().starts_with("bad image"));
}

#[test]
fn image_finds_geography_item() {
	let directory = repo();
	let item_dir = directory.path().join("geography/france");
	fs::create_dir_all(&item_dir).unwrap();
	fs::write(item_dir.join("item.toml"), GEOGRAPHY_ITEM).unwrap();
	let fake = fake_with_image();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	run(
		argument_list(&["learn", "image", "france", "1", "flag", "File:X.jpg"]),
		&world,
		&mut out,
	)
	.unwrap();

	assert_eq!(
		String::from_utf8(out).unwrap(),
		"saved france/picture-1.jpg by A\n"
	);
	assert_eq!(fs::read(item_dir.join("picture-1.jpg")).unwrap(), vec![7]);
}

fn image_usage_error(argument: &[&str]) -> String {
	let directory = repo();
	let _item_dir = add_iron(&directory);
	let fake = fake_with_image();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let error = run(argument_list(argument), &world, &mut Vec::new()).unwrap_err();

	assert!(matches!(error, Error::Command(_)), "{error}");
	error.to_string()
}

#[test]
fn image_slot_out_of_range_is_usage_error() {
	for slot in ["0", "7"] {
		let message = image_usage_error(&["learn", "image", "iron", slot, "use", "File:X.jpg"]);

		assert!(message.contains("1..=6"), "{message}");
	}
}

#[test]
fn image_unknown_kind_is_usage_error() {
	let message = image_usage_error(&["learn", "image", "iron", "2", "ore", "File:X.jpg"]);

	assert!(message.contains("unknown picture kind ore"), "{message}");
}

#[test]
fn image_fetch_failure_is_error() {
	let directory = repo();
	let _item_dir = add_iron(&directory);
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(image_arguments(), &world, &mut Vec::new());

	assert!(result.unwrap_err().to_string().contains("unreachable"));
}

#[test]
fn image_for_missing_item_is_error_and_never_fetches() {
	let directory = repo();
	let fake = fake_with_image();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(image_arguments(), &world, &mut Vec::new());

	assert_eq!(
		result.unwrap_err().to_string(),
		"no item iron in any subject"
	);
	assert_eq!(fake.request_list(), []);
}

#[test]
fn image_unlistable_subject_dir_is_store_error() {
	let directory = repo();
	let chemistry = directory.path().join("chemistry");
	fs::set_permissions(&chemistry, Permissions::from_mode(0o311)).unwrap();
	let fake = fake_with_image();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(image_arguments(), &world, &mut Vec::new());
	fs::set_permissions(&chemistry, Permissions::from_mode(0o755)).unwrap();

	assert_eq!(
		result.unwrap_err().to_string(),
		format!("{}: Permission denied (os error 13)", chemistry.display())
	);
}

#[test]
fn image_save_failure_is_error() {
	let directory = repo();
	let item_dir = add_iron(&directory);
	fs::write(item_dir.join("item.toml"), "id = [").unwrap();
	let fake = fake_with_image();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(image_arguments(), &world, &mut Vec::new());

	assert_eq!(
		result.unwrap_err().to_string(),
		"item: TOML parse error at line 1, column 7\n  |\n1 | id = [\n  |       ^\nunclosed array, expected `]`\n"
	);
}

#[test]
fn image_write_failure_is_error() {
	let directory = repo();
	let _item_dir = add_iron(&directory);
	let fake = fake_with_image();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(image_arguments(), &world, &mut ClosedWriter);

	assert_eq!(result.unwrap_err().to_string(), "closed");
}

fn clean_runner() -> FakeRunner {
	let runner = FakeRunner::new();
	runner.respond(
		GIT_STATUS,
		Output {
			success: true,
			stdout: String::new(),
			stderr: String::new(),
		},
	);
	runner
}

fn write_geography_card(card_dir: &Path) {
	fs::create_dir_all(card_dir).unwrap();
	fs::write(card_dir.join("style.css"), "css").unwrap();
	fs::write(card_dir.join("typed_answer.css"), "css").unwrap();
	fs::write(card_dir.join("movement.css"), "css").unwrap();
	fs::write(card_dir.join("rank.css"), "css").unwrap();
	for card in GEOGRAPHY_CARD_FILE_LIST {
		fs::write(card_dir.join(format!("{card}_front.html")), "{{name}}").unwrap();
		fs::write(card_dir.join(format!("{card}_back.html")), card).unwrap();
	}
}

fn sync_repo() -> tempfile::TempDir {
	let directory = repo();
	write_geography_card(&directory.path().join("geography/card"));
	let chemistry = directory.path().join("chemistry");
	fs::write(
		chemistry.join("index.tsv"),
		"id\tkind\tname\tsymbol\tnumber\twikipedia\niron\telement\tIron\tFe\t26\tIron\n",
	)
	.unwrap();
	write_card_fixture(&chemistry.join("card")).unwrap();
	fs::create_dir_all(chemistry.join("iron")).unwrap();
	fs::write(
		chemistry.join("iron/item.toml"),
		"hook = \"h\"\nid = \"iron\"\nkind = \"element\"\nname = \"Iron\"\nnumber = 26\nsources = [\"https://example.org\"]\nsymbol = \"Fe\"\ntags = [\"metal\"]\n\n[[picture]]\nauthor = \"A\"\ncaption = \"Cap\"\nfile = \"picture-1.jpg\"\nkind = \"nature\"\nlicense = \"CC0\"\nslot = 1\nsource = \"https://example.org/i\"\n",
	)
	.unwrap();
	fs::write(chemistry.join("iron/picture-1.jpg"), "iron").unwrap();
	fs::create_dir_all(directory.path().join("anki")).unwrap();
	fs::write(
		directory.path().join("anki/learn.toml"),
		"desktop_profile = \"p\"\n",
	)
	.unwrap();
	directory
}

fn add_gold(directory: &tempfile::TempDir) {
	let chemistry = directory.path().join("chemistry");
	let index = fs::read_to_string(chemistry.join("index.tsv")).unwrap();
	fs::write(
		chemistry.join("index.tsv"),
		format!("{index}gold\telement\tGold\tAu\t79\tGold\n"),
	)
	.unwrap();
	let item = fs::read_to_string(chemistry.join("iron/item.toml"))
		.unwrap()
		.replace("iron", "gold")
		.replace("Iron", "Gold")
		.replace("Fe", "Au")
		.replace("26", "79");
	fs::create_dir_all(chemistry.join("gold")).unwrap();
	fs::write(chemistry.join("gold/item.toml"), item).unwrap();
	fs::write(chemistry.join("gold/picture-1.jpg"), "gold").unwrap();
}

fn tree(path: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
	let mut found = BTreeMap::new();
	for entry in fs::read_dir(path).unwrap() {
		let entry_path = entry.unwrap().path();
		if entry_path.is_dir() {
			found.extend(tree(&entry_path));
		} else {
			let bytes = fs::read(&entry_path).unwrap();
			drop(found.insert(entry_path, bytes));
		}
	}
	found
}

#[test]
fn sync_command_prints_report() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	run(argument_list(&["learn", "sync"]), &world, &mut out).unwrap();

	assert_eq!(String::from_utf8(out).unwrap(), "created iron\n");
	assert_eq!(collection.sync_count(), 2);
	assert_eq!(runner.call_list(), [GIT_STATUS]);
}

#[test]
fn bridge_down_writes_nothing() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	collection.set_bridge_down();
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let before = tree(directory.path());

	let result = run(argument_list(&["learn", "sync"]), &world, &mut Vec::new());

	let message = result.unwrap_err().to_string();
	assert!(message.contains("Anki bridge (python -m anki_bridge)"));
	assert!(message.contains(FakeCollection::BRIDGE_DOWN));
	assert_eq!(tree(directory.path()), before);
}

#[test]
fn dirty_chemistry_stops_the_command() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	runner.respond(
		GIT_STATUS,
		Output {
			success: true,
			stdout: " M chemistry/iron/item.toml\n".to_owned(),
			stderr: String::new(),
		},
	);
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(argument_list(&["learn", "sync"]), &world, &mut Vec::new());

	assert!(
		result
			.unwrap_err()
			.to_string()
			.contains("chemistry/iron/item.toml")
	);
	assert_eq!(collection.sync_count(), 0);
}

#[test]
fn sync_help_names_setup() {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	run(
		argument_list(&["learn", "sync", "--help"]),
		&world,
		&mut out,
	)
	.unwrap();

	let text = String::from_utf8(out).unwrap();
	for needle in [
		"AnkiWeb",
		"AnkiDroid",
		"https://docs.ankiweb.net/syncing.html",
		"mastered",
		"committed",
		"progress.toml",
		"new cards",
	] {
		assert!(text.contains(needle), "missing {needle}");
	}
	assert!(text.is_ascii());
	assert_eq!(runner.call_list(), Vec::<String>::new());
}

#[test]
fn sync_write_failure_is_error() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(argument_list(&["learn", "sync"]), &world, &mut ClosedWriter);

	assert_eq!(result.unwrap_err().to_string(), "closed");
}

#[test]
fn sync_help_fits_eighty_columns() {
	for line in SYNC_LONG_ABOUT.lines() {
		assert!(line.len() <= 80, "{} columns: {line}", line.len());
	}
	assert!(SYNC_ABOUT.len() <= 80);
}

#[test]
fn sync_help_names_each_subject_folder() {
	assert!(SYNC_ABOUT.contains("each subject folder"));
	assert!(SYNC_LONG_ABOUT.starts_with("Sync each subject folder and anki/"));
	assert!(SYNC_LONG_ABOUT.contains("Each subject folder and anki/ must be committed"));
	assert!(!SYNC_LONG_ABOUT.contains("chemistry/ and anki/"));
}

#[test]
fn sync_help_names_per_subject_files() {
	for needle in [
		"anki/deck/<subject>/<section>.toml",
		"anki/deck/<subject>/fsrs.toml",
		"<subject>/<id>/progress.toml",
		"learn::geography",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
	assert!(!SYNC_LONG_ABOUT.contains("anki/deck/chemistry/"));
}

#[test]
fn sync_help_names_parent_deck_and_limits() {
	for needle in [
		"anki/deck/learn/<section>.toml",
		"anki/deck/learn/daily_limit.toml",
		"Parent deck limits:",
		"at least the sum of",
		"20 + 30 = 50",
		"200 + 300 = 500",
		"learn deck options",
		"run sync again",
		"learn moved back to its own preset",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

#[test]
fn sync_help_explains_geography_judge() {
	for needle in [
		"Typed answers, geography:",
		"variant, official is <name>",
		"within 15%",
		"no answer",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

#[test]
fn sync_help_explains_geography_note_added_in_anki() {
	for needle in [
		"A learn-geography note added in Anki",
		"geography/<id>/item.toml",
		"tag todo",
		"finish the todo entry in the repo, then learn check",
		"The note's other fields are not kept",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
	assert!(!SYNC_LONG_ABOUT.contains("geography entries are created in the repo"));
}

#[test]
fn optimize_help_names_per_subject_files() {
	for needle in ["anki/deck/<subject>/fsrs.toml", "learn::<subject>"] {
		assert!(OPTIMIZE_LONG_ABOUT.contains(needle), "missing {needle}");
	}
	assert!(!OPTIMIZE_LONG_ABOUT.contains("chemistry"));
}

#[test]
fn sync_help_explains_phone_unmaster() {
	assert!(
		SYNC_LONG_ABOUT.contains("adds it back"),
		"phone-only tag removal is explained"
	);
}

#[test]
fn sync_help_explains_flags() {
	for needle in [
		"progress, mastered, flags,",
		"Flags:",
		"`flag = \"red\"`",
		"\"<id> <card> flagged <color>\"",
		"delete the flag line and commit: the next sync clears the",
		"Adding or changing the flag line in progress.toml sets it in Anki",
		"Anki's flag wins",
		"Sync the phone with AnkiWeb before and after `learn sync`",
		"(Anki keeps the newer card)",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

#[test]
fn sync_help_explains_notes_added_in_anki() {
	for needle in [
		"Notes added in Anki:",
		"\"<id> added from Anki\"",
		"\"<id> not added: <reason>\"",
		"kebab-case",
		"snake_case",
		"new_caledonia",
		"<subject>/<id>/ without item.toml",
		"every note except items tagged todo",
		"`learn image`",
		"`learn rank`",
		"add sources in item.toml and the wikipedia title in\n    index.tsv",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

#[test]
fn sync_help_explains_deletes_both_ways() {
	for needle in [
		"Deleting an item:",
		"\"deleted in Anki <id>\"",
		"\"deleted in repo <id>\"",
		"\"every <subject> note is missing in Anki\"",
		"Delete <subject>/sync.tsv",
		"<subject>/sync.tsv in the repo",
		"To keep an item sync deleted in the repo",
		"commit sync.tsv as written",
		"`git checkout .` restores the sync.tsv row too",
		"note id \"<raw>\" looks like item <id>",
		"<subject>/sync.tsv in the repo, and commit",
		"To delete a whole subject",
		"delete its items in the repo and commit",
		"and deletes items when their note is deleted in Anki",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
	assert!(!SYNC_LONG_ABOUT.contains("is never added back"));
}

#[test]
fn later_subject_failure_still_prints_earlier_deletes() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	add_gold(&directory);
	run(argument_list(&["learn", "sync"]), &world, &mut Vec::new()).unwrap();
	let found = collection.find_notes("note:learn-chemistry").unwrap();
	let iron = collection
		.notes_info(&found)
		.unwrap()
		.into_iter()
		.find(|note| note.field["id"] == "iron")
		.unwrap();
	collection.delete_note(iron.note_id);
	let _france = collection
		.add_note(&NewNote {
			deck: "learn::geography".to_owned(),
			field: BTreeMap::from([
				("id".to_owned(), "france".to_owned()),
				("name".to_owned(), "France".to_owned()),
			]),
			model: "learn-geography".to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap();
	let geography = directory.path().join("geography");
	fs::set_permissions(&geography, Permissions::from_mode(0o555)).unwrap();
	let mut out = Vec::new();

	let result = run(argument_list(&["learn", "sync"]), &world, &mut out);

	fs::set_permissions(&geography, Permissions::from_mode(0o755)).unwrap();
	assert_eq!(String::from_utf8(out).unwrap(), "deleted in repo iron\n");
	assert!(result.is_err());
}

#[test]
fn first_subject_failure_without_change_prints_no_nothing_to_do() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	add_gold(&directory);
	run(argument_list(&["learn", "sync"]), &world, &mut Vec::new()).unwrap();
	let found = collection.find_notes("note:learn-chemistry").unwrap();
	let iron = collection
		.notes_info(&found)
		.unwrap()
		.into_iter()
		.find(|note| note.field["id"] == "iron")
		.unwrap();
	collection.delete_note(iron.note_id);
	let chemistry = directory.path().join("chemistry");
	fs::set_permissions(&chemistry, Permissions::from_mode(0o555)).unwrap();
	let mut out = Vec::new();

	let result = run(argument_list(&["learn", "sync"]), &world, &mut out);

	fs::set_permissions(&chemistry, Permissions::from_mode(0o755)).unwrap();
	assert_eq!(String::from_utf8(out).unwrap(), "");
	assert!(result.is_err());
}

#[test]
fn final_sync_failure_still_prints_report() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	collection.fail_call("sync", 1);
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	let result = run(argument_list(&["learn", "sync"]), &world, &mut out);

	assert_eq!(String::from_utf8(out).unwrap(), "created iron\n");
	assert!(
		result
			.unwrap_err()
			.to_string()
			.contains("forced failure of sync")
	);
}

#[test]
fn sync_long_about_has_login_and_no_open_anki() {
	assert!(SYNC_LONG_ABOUT.contains("`learn login`"));
	assert!(!SYNC_LONG_ABOUT.contains("Anki must be open"));
}

#[test]
fn sync_help_keeps_edits_around_manual_steps() {
	for needle in [
		"Before changing the note type, run `learn sync` once, so Anki edits",
		"2. Sync Anki desktop (or open it: it syncs on open), then",
		"The first `learn sync` gets the collection from AnkiWeb",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

#[test]
fn sync_help_names_review_step() {
	assert!(SYNC_LONG_ABOUT.contains("commit `sync.tsv`"));
	assert!(SYNC_LONG_ABOUT.contains("revert that hunk"));
}

#[test]
fn sync_help_says_upload_on_first_sync() {
	assert!(SYNC_LONG_ABOUT.contains("before the first `learn sync`"));
	assert!(SYNC_LONG_ABOUT.contains("choose Upload"));
}

#[test]
fn sync_help_names_anki_dir_and_conflict() {
	for needle in [
		"anki/",
		"anki/synced.toml",
		"<<<<<<< repo",
		"=======",
		">>>>>>> anki",
		"resolve",
		"conflict on",
		"settings written to anki/ from Anki",
		"if Anki cannot unset it, sync stops and names the key",
		"changes no setting in\n    Anki",
		"it may also fit the weights",
		"moved back to its own preset from <preset>",
		"`learn sync` or `learn optimize`",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

#[test]
fn sync_help_drops_manual_burying_and_new_card_note() {
	assert!(!SYNC_LONG_ABOUT.contains("Bury new siblings"));
	assert!(!SYNC_LONG_ABOUT.contains("not set by sync"));
	assert!(!SYNC_LONG_ABOUT.contains("same day; then sync Anki desktop."));
}

#[test]
fn sync_command_writes_anki_dir_at_repo_root() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	collection.seed_settings(SettingMap::from([(
		"collection/scheduling".to_owned(),
		BTreeMap::from([("fsrs".to_owned(), json!(true))]),
	)]));
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	run(argument_list(&["learn", "sync"]), &world, &mut Vec::new()).unwrap();

	assert_eq!(
		fs::read_to_string(directory.path().join("anki/collection/scheduling.toml")).unwrap(),
		"fsrs = true\n"
	);
}

#[test]
fn sync_command_stops_on_conflict_marker() {
	let directory = sync_repo();
	let anki = directory.path().join("anki/collection");
	fs::create_dir_all(&anki).unwrap();
	fs::write(
		anki.join("review.toml"),
		"<<<<<<< repo\nx = 1\n=======\nx = 2\n>>>>>>> anki\n",
	)
	.unwrap();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(argument_list(&["learn", "sync"]), &world, &mut Vec::new());

	assert_eq!(
		result.unwrap_err().to_string(),
		"resolve the conflict in anki/collection/review.toml"
	);
	assert_eq!(collection.sync_count(), 0);
}

#[test]
fn sync_command_reports_parent_limit_error() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	collection.seed_settings(SettingMap::from([
		(
			"deck/learn/daily_limit".to_owned(),
			BTreeMap::from([
				("new_per_day".to_owned(), json!(20_i32)),
				("review_per_day".to_owned(), json!(200_i32)),
			]),
		),
		(
			"deck/chemistry/daily_limit".to_owned(),
			BTreeMap::from([
				("new_per_day".to_owned(), json!(20_i32)),
				("review_per_day".to_owned(), json!(200_i32)),
			]),
		),
		(
			"deck/geography/daily_limit".to_owned(),
			BTreeMap::from([
				("new_per_day".to_owned(), json!(30_i32)),
				("review_per_day".to_owned(), json!(300_i32)),
			]),
		),
	]));
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);

	let result = run(argument_list(&["learn", "sync"]), &world, &mut Vec::new());

	assert_eq!(
		result.unwrap_err().to_string(),
		"learn: new_per_day 20 is below the sum of subject limits 50 (learn::chemistry 20 + learn::geography 30): raise new_per_day to at least 50; see learn sync --help, \"Parent deck limits\""
	);
}

#[test]
fn sync_help_names_both_full_sync_sides() {
	assert!(SYNC_LONG_ABOUT.contains("Upload keeps"));
	assert!(SYNC_LONG_ABOUT.contains("Download keeps"));
	assert!(SYNC_LONG_ABOUT.contains("new or empty AnkiWeb account"));
}

#[test]
fn sync_help_lists_note_type_steps() {
	for needle in [
		"Note type changed",
		"Manage Note Types",
		"Upload",
		"Check Media",
		"Removing a picture",
		"Empty Cards",
		"temporary",
		"Basic",
		"Delete only $XDG_DATA_HOME/learn/collection.anki2",
		"never collection.media or collection.media.db2",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

fn run_login(login: &Login, out: &mut dyn Write) -> Result<(), Error> {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let world = world(&directory, &fake, &clock, &collection, &runner, login);

	run(argument_list(&["learn", "login"]), &world, out)
}

#[test]
fn login_asks_and_logs_in() {
	let login = Login {
		account: FakeAccount::new(),
		prompt: FakePrompt::new(&["user"], &["pass"]),
		..Login::idle()
	};
	let mut out = Vec::new();

	run_login(&login, &mut out).unwrap();

	assert_eq!(String::from_utf8(out).unwrap(), "logged in to AnkiWeb\n");
	assert_eq!(
		login.prompt.label_list(),
		["AnkiWeb username: ", "AnkiWeb password: "]
	);
	assert_eq!(
		login.account.login_list(),
		[("user".to_owned(), "pass".to_owned())]
	);
}

#[test]
fn login_failure_is_error() {
	let refused = anki::Error::Anki("AnkiWeb ID or password was incorrect".to_owned());
	let login = Login {
		account: FakeAccount::failing(refused),
		prompt: FakePrompt::new(&["user"], &["bad"]),
		..Login::idle()
	};
	let mut out = Vec::new();

	let message = run_login(&login, &mut out).unwrap_err().to_string();

	assert_eq!(message, "Anki: AnkiWeb ID or password was incorrect");
	assert_eq!(out, b"");
}

#[test]
fn login_prompt_failure_is_error() {
	let login = Login::idle();

	let message = run_login(&login, &mut Vec::new()).unwrap_err().to_string();

	assert!(message.starts_with("AnkiWeb login prompt: "), "{message}");
	assert_eq!(login.account.login_list(), Vec::new());
}

#[test]
fn login_password_prompt_failure_is_error() {
	let login = Login {
		account: FakeAccount::new(),
		prompt: FakePrompt::new(&["user"], &[]),
		..Login::idle()
	};

	let message = run_login(&login, &mut Vec::new()).unwrap_err().to_string();

	assert!(message.starts_with("AnkiWeb login prompt: "), "{message}");
	assert_eq!(login.account.login_list(), Vec::new());
}

#[test]
fn login_write_failure_is_error() {
	let login = Login {
		account: FakeAccount::new(),
		prompt: FakePrompt::new(&["user"], &["pass"]),
		..Login::idle()
	};

	let message = run_login(&login, &mut ClosedWriter)
		.unwrap_err()
		.to_string();

	assert_eq!(message, "closed");
}

#[test]
fn sync_help_and_flow_unchanged() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	run(argument_list(&["learn", "sync"]), &world, &mut out).unwrap();

	assert_eq!(String::from_utf8(out).unwrap(), "created iron\n");
	assert_eq!(collection.sync_count(), 2);
	assert_eq!(login.prompt.label_list(), Vec::<String>::new());
	assert_eq!(login.account.login_list(), Vec::new());
	assert!(SYNC_LONG_ABOUT.contains("AnkiWeb"));
}

#[test]
fn sync_help_names_number_card() {
	for needle in [
		"but the\n    `name` and `number` cards",
		"the symbol on the `name` card",
		"number on the `number` card (exact digits)",
		"- wrong digit (\"62\" for \"26\"): Again",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

#[test]
fn sync_help_names_typed_answer_and_upload() {
	for needle in [
		"Typed answers",
		"leave the box empty",
		"Show Answer",
		"accepted variant",
		"Good or Hard",
		"case slip: Good",
		"misspelling",
		"Again",
		"never wrong",
		"name_variant",
		"Note type extended",
		"one-way upload",
		"choose Download",
		"A review not on AnkiWeb before the run is lost",
		"retried upload",
		"reviews, edits and setting changes",
		"synced to AnkiWeb between the failed run and the retry",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
	assert!(SYNC_LONG_ABOUT.contains("Note type changed:"));
	assert!(SYNC_LONG_ABOUT.contains("removed, renamed or reordered"));
}

#[test]
fn learn_optimize_runs_step() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	collection.seed_fsrs_fit(vec![0.5_f64, 1.5_f64]);
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	run(argument_list(&["learn", "optimize"]), &world, &mut out).unwrap();

	assert_eq!(
		String::from_utf8(out).unwrap(),
		"FSRS optimized\nFSRS optimized\n"
	);
	assert_eq!(collection.sync_count(), 2);
	assert_eq!(runner.call_list(), [GIT_STATUS]);
	assert_eq!(
		fs::read_to_string(directory.path().join("anki/deck/chemistry/fsrs.toml")).unwrap(),
		"weight = [0.5, 1.5]\n"
	);
}

#[test]
fn learn_optimize_final_sync_failure_still_prints_report() {
	let directory = sync_repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	collection.fail_call("sync", 1);
	let runner = clean_runner();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	let result = run(argument_list(&["learn", "optimize"]), &world, &mut out);

	assert_eq!(
		String::from_utf8(out).unwrap(),
		"FSRS optimize skipped: too few reviews\nFSRS optimize skipped: too few reviews\n"
	);
	assert!(result.is_err());
}

#[test]
fn optimize_help_names_its_about() {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let runner = FakeRunner::new();
	let login = Login::idle();
	let world = world(&directory, &fake, &clock, &collection, &runner, &login);
	let mut out = Vec::new();

	run(argument_list(&["learn", "--help"]), &world, &mut out).unwrap();
	run(
		argument_list(&["learn", "optimize", "--help"]),
		&world,
		&mut out,
	)
	.unwrap();

	let text = String::from_utf8(out).unwrap();
	assert!(text.contains("Fit FSRS to your reviews now"));
	assert!(text.contains("anki/learn.toml"));
	assert!(text.contains("FSRS optimized: weights unchanged"));
	assert!(text.contains("run `learn sync` first"));
	assert!(text.contains("moved back to its own preset from <preset>"));
}

#[test]
fn optimize_help_fits_eighty_columns() {
	for line in OPTIMIZE_LONG_ABOUT.lines() {
		assert!(line.len() <= 80, "{} columns: {line}", line.len());
	}
}

#[test]
fn sync_help_names_optimize_and_leech() {
	for text in [
		"optimize_every_days",
		"FSRS optimized",
		"learn optimize",
		"leech: rework its hook, picture or caption",
		"remove the leech tag",
		"FSRS optimized: weights unchanged",
		"optimize_every_days days later",
	] {
		assert!(SYNC_LONG_ABOUT.contains(text), "{text}");
	}
}

#[test]
fn sync_help_names_onigiri_settings_file_profile_and_closed_anki() {
	for needle in [
		"anki/desktop/onigiri.toml",
		"desktop_profile",
		"close Anki desktop",
	] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}

#[test]
fn sync_help_names_onigiri_collection_file_and_skip() {
	for needle in ["anki/collection/onigiri.toml", "setting skipped"] {
		assert!(SYNC_LONG_ABOUT.contains(needle), "missing {needle}");
	}
}
