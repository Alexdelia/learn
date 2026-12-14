use std::fs;

use anki::{Collection as _, MovedBack};
use chemistry::Chemistry;
use jiff::civil::date;
use serde_json::{Value, json};
use setting::{Base, SettingMap, load_base, save_base};
use store::Store;
use subject::Subject as _;
use test_support::{FakeCollection, FakeSubject};

use crate::error::Error;
use crate::report::{Report, SettingKey, render_report};
use crate::setting_step::{load_setting, sync_setting};

const SCHEDULING: &str = "collection/scheduling";
const SCHEDULING_FILE: &str = "anki/collection/scheduling.toml";
const BASE_FILE: &str = "anki/synced.toml";
const DECK: [&str; 1] = ["learn::chemistry"];

fn store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn setting<const COUNT: usize>(entry_list: [(&str, &str, Value); COUNT]) -> SettingMap {
	let mut map = SettingMap::new();
	for (path, key, value) in entry_list {
		drop(
			map.entry(path.to_owned())
				.or_default()
				.insert(key.to_owned(), value),
		);
	}
	map
}

fn run_step(collection: &FakeCollection, store: &Store) -> Result<Report, Error> {
	let loaded = load_setting(store)?;
	let mut report = Report::default();
	sync_setting(collection, store, &loaded, &mut report, &[Chemistry.name()])?;
	Ok(report)
}

fn text(store: &Store, path: &str) -> String {
	store.read_text(path).unwrap().unwrap()
}

fn collection_with(map: SettingMap) -> FakeCollection {
	let collection = FakeCollection::new();
	collection.seed_settings(map);
	collection
}

fn no_pair() -> Vec<SettingKey> {
	Vec::new()
}

fn pair(path: &str, key: &str) -> Vec<SettingKey> {
	vec![SettingKey {
		key: key.to_owned(),
		path: path.to_owned(),
	}]
}

#[test]
fn first_run_writes_anki_dir() {
	let (_directory, store) = store();
	let anki = setting([
		(SCHEDULING, "fsrs", json!(true)),
		("deck/chemistry/daily_limit", "new_per_day", json!(20_i32)),
	]);
	let collection = collection_with(anki.clone());

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(text(&store, SCHEDULING_FILE), "fsrs = true\n");
	assert_eq!(
		text(&store, "anki/deck/chemistry/daily_limit.toml"),
		"new_per_day = 20\n"
	);
	assert_eq!(load_base(&store).unwrap().setting, anki);
	assert_eq!(collection.settings(&DECK).unwrap().setting, anki);
	assert_eq!(
		report,
		Report {
			setting_written: true,
			..Report::default()
		}
	);
}

#[test]
fn first_run_reports_written_anki_dir() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));

	let report = run_step(&collection, &store).unwrap();

	assert!(report.setting_written);
	assert_eq!(
		render_report(&report),
		"settings written to anki/ from Anki: review and commit\n"
	);
}

#[test]
fn first_run_without_anki_setting_reports_nothing() {
	let (_directory, store) = store();

	let report = run_step(&FakeCollection::new(), &store).unwrap();

	assert_eq!(report, Report::default());
}

#[test]
fn unchanged_second_run_reports_nothing() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));
	drop(run_step(&collection, &store).unwrap());

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(text(&store, SCHEDULING_FILE), "fsrs = true\n");
}

#[test]
fn repo_change_reaches_anki() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));
	drop(run_step(&collection, &store).unwrap());
	store.write(SCHEDULING_FILE, b"fsrs = false\n").unwrap();

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(
		collection.settings(&DECK).unwrap().setting,
		setting([(SCHEDULING, "fsrs", json!(false))])
	);
	assert_eq!(report.setting_pushed, pair(SCHEDULING, "fsrs"));
	assert_eq!(report.setting_pulled, no_pair());
	assert_eq!(report.setting_conflict, no_pair());
	assert_eq!(
		load_base(&store).unwrap().setting,
		setting([(SCHEDULING, "fsrs", json!(false))])
	);
}

#[test]
fn anki_change_reaches_repo() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));
	drop(run_step(&collection, &store).unwrap());
	collection.seed_settings(setting([(SCHEDULING, "fsrs", json!(false))]));

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(text(&store, SCHEDULING_FILE), "fsrs = false\n");
	assert_eq!(report.setting_pulled, pair(SCHEDULING, "fsrs"));
	assert_eq!(report.setting_pushed, no_pair());
	assert_eq!(
		load_base(&store).unwrap().setting,
		setting([(SCHEDULING, "fsrs", json!(false))])
	);
}

#[test]
fn conflict_written_and_reported_rest_of_run_done() {
	let (_directory, store) = store();
	let collection = collection_with(setting([
		(SCHEDULING, "learn_ahead", json!(1_i32)),
		(SCHEDULING, "fsrs", json!(true)),
	]));
	drop(run_step(&collection, &store).unwrap());
	store
		.write(SCHEDULING_FILE, b"fsrs = true\nlearn_ahead = 2\n")
		.unwrap();
	collection.seed_settings(setting([
		(SCHEDULING, "learn_ahead", json!(3_i32)),
		(SCHEDULING, "fsrs", json!(false)),
	]));

	let report = run_step(&collection, &store).unwrap();

	let written = text(&store, SCHEDULING_FILE);
	assert!(
		written.contains("<<<<<<< repo\nlearn_ahead = 2\n=======\nlearn_ahead = 3\n>>>>>>> anki")
	);
	assert!(written.contains("fsrs = false"));
	assert_eq!(report.setting_conflict, pair(SCHEDULING, "learn_ahead"));
	assert_eq!(report.setting_pulled, pair(SCHEDULING, "fsrs"));
	assert_eq!(
		collection.settings(&DECK).unwrap().setting,
		setting([
			(SCHEDULING, "learn_ahead", json!(3_i32)),
			(SCHEDULING, "fsrs", json!(false)),
		])
	);
	assert_eq!(
		load_base(&store).unwrap().setting,
		setting([
			(SCHEDULING, "learn_ahead", json!(3_i32)),
			(SCHEDULING, "fsrs", json!(false)),
		])
	);
	assert_eq!(
		load_setting(&store).err(),
		Some(Error::Setting(setting::Error::Conflict(
			SCHEDULING_FILE.to_owned()
		)))
	);
}

#[test]
fn failed_apply_keeps_old_base() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));
	drop(run_step(&collection, &store).unwrap());
	store.write(SCHEDULING_FILE, b"fsrs = false\n").unwrap();
	let base_before = text(&store, BASE_FILE);
	collection.fail_call("set_settings", 0);

	let result = run_step(&collection, &store);

	assert!(matches!(result, Err(Error::Anki(_))));
	assert_eq!(text(&store, BASE_FILE), base_before);
	assert_eq!(text(&store, SCHEDULING_FILE), "fsrs = false\n");
}

#[test]
fn failed_read_changes_nothing() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));
	collection.fail_call("settings", 0);

	let result = run_step(&collection, &store);

	assert!(matches!(result, Err(Error::Anki(_))));
	assert_eq!(store.read_text(BASE_FILE).unwrap(), None);
	assert_eq!(store.read_text(SCHEDULING_FILE).unwrap(), None);
}

#[test]
fn last_fit_survives_the_step() {
	let (_directory, store) = store();
	let anki = setting([(SCHEDULING, "fsrs", json!(true))]);
	store.write(SCHEDULING_FILE, b"fsrs = true\n").unwrap();
	save_base(
		&store,
		&Base {
			last_fit: Some(date(2026, 11, 1)),
			setting: anki.clone(),
		},
	)
	.unwrap();
	let collection = collection_with(anki);

	drop(run_step(&collection, &store).unwrap());

	assert_eq!(load_base(&store).unwrap().last_fit, Some(date(2026, 11, 1)));
}

#[test]
fn unreadable_repo_file_is_error() {
	let (_directory, store) = store();
	store.write(SCHEDULING_FILE, b"fsrs = [").unwrap();

	let error = run_step(&FakeCollection::new(), &store).err().unwrap();

	assert!(matches!(
		error,
		Error::Setting(setting::Error::Parse { message, path })
			if path == SCHEDULING_FILE && !message.is_empty()
	));
}

#[test]
fn unreadable_base_is_error() {
	let (_directory, store) = store();
	store.write(BASE_FILE, b"last_fit = [").unwrap();

	let error = load_setting(&store).err().unwrap();

	assert!(matches!(
		error,
		Error::Setting(setting::Error::Parse { message, path })
			if path == BASE_FILE && !message.is_empty()
	));
}

#[test]
fn anki_key_that_is_not_a_toml_key_is_error() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "bad key", json!(true))]));

	let result = run_step(&collection, &store);

	assert_eq!(
		result.err(),
		Some(Error::Setting(setting::Error::BadKey("bad key".to_owned())))
	);
	assert_eq!(store.read_text(BASE_FILE).unwrap(), None);
}

#[test]
fn unwritable_base_is_error() {
	let (directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));
	drop(run_step(&collection, &store).unwrap());
	collection.seed_settings(setting([(SCHEDULING, "fsrs", json!(false))]));
	let path = directory.path().join(BASE_FILE);
	let mut permission = fs::metadata(&path).unwrap().permissions();
	permission.set_readonly(true);
	fs::set_permissions(&path, permission).unwrap();

	let result = run_step(&collection, &store);

	assert!(matches!(
		result,
		Err(Error::Setting(setting::Error::Store(_)))
	));
}

#[test]
fn deck_moved_back_to_its_own_preset_is_reported() {
	let (_directory, store) = store();
	let collection = FakeCollection::new();
	collection.move_off_own_preset("learn::chemistry", "Default");

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(
		report.moved_back,
		[MovedBack {
			deck: "learn::chemistry".to_owned(),
			preset: "Default".to_owned(),
		}]
	);
}

#[test]
fn parent_deck_moved_back_to_its_own_preset_is_reported() {
	let (_directory, store) = store();
	let collection = FakeCollection::new();
	collection.move_off_own_preset("learn", "Default");

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(
		report.moved_back,
		[MovedBack {
			deck: "learn".to_owned(),
			preset: "Default".to_owned(),
		}]
	);
}

#[test]
fn first_run_covers_every_deck() {
	let (_directory, store) = store();
	let anki = setting([
		("deck/alpha/daily_limit", "new_per_day", json!(20_i32)),
		("deck/beta/daily_limit", "new_per_day", json!(5_i32)),
	]);
	let collection = collection_with(anki.clone());
	let name_list = [FakeSubject::alpha().name(), FakeSubject::beta().name()];
	let loaded = load_setting(&store).unwrap();

	sync_setting(
		&collection,
		&store,
		&loaded,
		&mut Report::default(),
		&name_list,
	)
	.unwrap();

	assert_eq!(
		text(&store, "anki/deck/alpha/daily_limit.toml"),
		"new_per_day = 20\n"
	);
	assert_eq!(
		text(&store, "anki/deck/beta/daily_limit.toml"),
		"new_per_day = 5\n"
	);
	assert_eq!(
		collection
			.settings(&["learn::alpha", "learn::beta"])
			.unwrap()
			.setting,
		anki
	);
}
