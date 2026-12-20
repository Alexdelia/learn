use std::fs;

use anki::{Collection as _, MovedBack};
use chemistry::Chemistry;
use jiff::civil::date;
use serde_json::{Value, json};
use setting::{Base, NOT_BARE, NULL_INSIDE, SettingMap, load_base, save_base};
use store::Store;
use subject::{Subject as _, SubjectName};
use test_support::{FakeCollection, FakeSubject};

use crate::error::Error;
use crate::report::{Report, SettingKey, SkippedSetting, render_report};
use crate::setting_step::{load_setting, sync_setting};

const SCHEDULING: &str = "collection/scheduling";
const SCHEDULING_FILE: &str = "anki/collection/scheduling.toml";
const BASE_FILE: &str = "anki/synced.toml";
const DECK: [&str; 2] = ["learn", "learn::chemistry"];
const PARENT_LIMIT: &str = "deck/learn/daily_limit";
const ALPHA_LIMIT: &str = "deck/alpha/daily_limit";
const BETA_LIMIT: &str = "deck/beta/daily_limit";
const ALPHA_BETA_DECKS: [&str; 3] = ["learn", "learn::alpha", "learn::beta"];
const ONIGIRI: &str = "collection/onigiri";
const ONIGIRI_FILE: &str = "anki/collection/onigiri.toml";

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
	run_step_with(collection, store, &[Chemistry.name()])
}

fn run_step_with(
	collection: &FakeCollection,
	store: &Store,
	name_list: &[SubjectName],
) -> Result<Report, Error> {
	let loaded = load_setting(store)?;
	let mut report = Report::default();
	sync_setting(collection, store, &loaded, &mut report, name_list)?;
	Ok(report)
}

fn limit_map(parent_new: i32, parent_review: i32) -> SettingMap {
	setting([
		(PARENT_LIMIT, "new_per_day", json!(parent_new)),
		(PARENT_LIMIT, "review_per_day", json!(parent_review)),
		(ALPHA_LIMIT, "new_per_day", json!(20_i32)),
		(ALPHA_LIMIT, "review_per_day", json!(200_i32)),
		(BETA_LIMIT, "new_per_day", json!(30_i32)),
		(BETA_LIMIT, "review_per_day", json!(300_i32)),
	])
}

fn with_scheduling(mut map: SettingMap, key: &str, value: Value) -> SettingMap {
	drop(
		map.entry(SCHEDULING.to_owned())
			.or_default()
			.insert(key.to_owned(), value),
	);
	map
}

fn alpha_beta_name_list() -> [SubjectName; 2] {
	[FakeSubject::alpha().name(), FakeSubject::beta().name()]
}

fn parent_limit_error(key: &str, value: i64, subject_list: &[(&str, i64)], minimum: i64) -> Error {
	Error::ParentLimit {
		key: key.to_owned(),
		value,
		subject_list: subject_list
			.iter()
			.map(|&(deck, subject_value)| (deck.to_owned(), subject_value))
			.collect(),
		minimum,
	}
}

fn ready_parent_limits() -> (tempfile::TempDir, Store, FakeCollection, [SubjectName; 2]) {
	let (directory, store) = store();
	let collection = collection_with(with_scheduling(limit_map(50, 500), "fsrs", json!(true)));
	let name_list = alpha_beta_name_list();
	drop(run_step_with(&collection, &store, &name_list).unwrap());
	(directory, store, collection, name_list)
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
		(PARENT_LIMIT, "new_per_day", json!(20_i32)),
		("deck/chemistry/daily_limit", "new_per_day", json!(20_i32)),
	]);
	let collection = collection_with(anki.clone());

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(text(&store, SCHEDULING_FILE), "fsrs = true\n");
	assert_eq!(
		text(&store, "anki/deck/learn/daily_limit.toml"),
		"new_per_day = 20\n"
	);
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
fn anki_key_that_is_not_a_toml_key_is_skipped() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(SCHEDULING, "bad key", json!(true))]));

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(report.setting_skipped.len(), 1);
	assert_eq!(load_base(&store).unwrap().setting, SettingMap::new());
}

#[test]
fn unwritable_repo_file_is_error() {
	let (directory, store) = store();
	fs::create_dir_all(directory.path().join(SCHEDULING_FILE)).unwrap();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));

	let result = run_step(&collection, &store);

	assert!(matches!(
		result,
		Err(Error::Setting(setting::Error::Store(_)))
	));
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
		("deck/learn/daily_limit", "new_per_day", json!(25_i32)),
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
		text(&store, "anki/deck/learn/daily_limit.toml"),
		"new_per_day = 25\n"
	);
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
			.settings(&["learn", "learn::alpha", "learn::beta"])
			.unwrap()
			.setting,
		anki
	);
}

#[test]
fn first_run_parent_limit_error_writes_parent_file_and_spares_anki() {
	let (_directory, store) = store();
	let anki = limit_map(20, 200);
	let collection = collection_with(anki.clone());
	collection.move_off_own_preset("learn", "Default");
	let name_list = [FakeSubject::alpha().name(), FakeSubject::beta().name()];

	let error = run_step_with(&collection, &store, &name_list).unwrap_err();

	assert_eq!(
		error,
		Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 20,
			subject_list: vec![
				("learn::alpha".to_owned(), 20),
				("learn::beta".to_owned(), 30),
			],
			minimum: 50,
		}
	);
	assert_eq!(
		text(&store, "anki/deck/learn/daily_limit.toml"),
		"new_per_day = 20\nreview_per_day = 200\n"
	);
	assert_eq!(load_base(&store).unwrap().setting, anki);
	assert_eq!(
		collection
			.settings(&["learn", "learn::alpha", "learn::beta"])
			.unwrap()
			.setting,
		anki
	);
	assert_eq!(collection.settings(&["learn"]).unwrap().moved_back, []);
}

#[test]
fn parent_limit_failure_pulls_anki_edit_and_reverts_pushed_base() {
	let (_directory, store, collection, name_list) = ready_parent_limits();
	store
		.write(
			"anki/deck/learn/daily_limit.toml",
			b"new_per_day = 60\nreview_per_day = 100\n",
		)
		.unwrap();
	let anki = with_scheduling(limit_map(50, 500), "fsrs", json!(false));
	collection.seed_settings(anki.clone());

	let error = run_step_with(&collection, &store, &name_list).unwrap_err();

	assert_eq!(
		error,
		parent_limit_error(
			"review_per_day",
			100,
			&[("learn::alpha", 200_i64), ("learn::beta", 300_i64)],
			500,
		)
	);
	assert_eq!(
		collection.settings(&ALPHA_BETA_DECKS).unwrap().setting,
		anki
	);
	assert_eq!(text(&store, SCHEDULING_FILE), "fsrs = false\n");
	assert_eq!(
		text(&store, "anki/deck/learn/daily_limit.toml"),
		"new_per_day = 60\nreview_per_day = 100\n"
	);
	let failed_base = load_base(&store).unwrap().setting;
	assert_eq!(failed_base[SCHEDULING]["fsrs"], json!(false));
	assert_eq!(
		failed_base["deck/learn/daily_limit"]["new_per_day"],
		json!(50_i32)
	);
	assert_eq!(
		failed_base["deck/learn/daily_limit"]["review_per_day"],
		json!(500_i32)
	);
}

#[test]
fn parent_limit_failure_retries_reverted_push_next_run() {
	let (_directory, store, collection, name_list) = ready_parent_limits();
	store
		.write(
			"anki/deck/learn/daily_limit.toml",
			b"new_per_day = 60\nreview_per_day = 100\n",
		)
		.unwrap();
	collection.seed_settings(with_scheduling(limit_map(50, 500), "fsrs", json!(false)));
	drop(run_step_with(&collection, &store, &name_list).unwrap_err());
	store
		.write(
			"anki/deck/learn/daily_limit.toml",
			b"new_per_day = 60\nreview_per_day = 500\n",
		)
		.unwrap();

	let report = run_step_with(&collection, &store, &name_list).unwrap();

	let updated = collection.settings(&ALPHA_BETA_DECKS).unwrap().setting;
	assert_eq!(
		updated["deck/learn/daily_limit"]["new_per_day"],
		json!(60_i32)
	);
	assert_eq!(
		updated["deck/learn/daily_limit"]["review_per_day"],
		json!(500_i32)
	);
	assert!(report.setting_pushed.contains(&SettingKey {
		path: "deck/learn/daily_limit".to_owned(),
		key: "new_per_day".to_owned(),
	}));
	let saved = load_base(&store).unwrap().setting;
	assert_eq!(
		saved["deck/learn/daily_limit"]["new_per_day"],
		json!(60_i32)
	);
	assert_eq!(
		saved["deck/learn/daily_limit"]["review_per_day"],
		json!(500_i32)
	);
}

#[test]
fn parent_limit_failure_reverts_added_repo_key_and_drops_empty_section() {
	let (_directory, store) = store();
	let initial = limit_map(50, 500);
	let collection = collection_with(initial);
	let name_list = [FakeSubject::alpha().name(), FakeSubject::beta().name()];
	drop(run_step_with(&collection, &store, &name_list).unwrap());
	store
		.write(
			"anki/deck/learn/daily_limit.toml",
			b"new_per_day = 20\nnew_per_day_minimum = 5\nreview_per_day = 500\n",
		)
		.unwrap();
	store
		.write("anki/deck/learn/new_card.toml", b"easy_interval = 5\n")
		.unwrap();

	let error = run_step_with(&collection, &store, &name_list).unwrap_err();

	assert_eq!(
		error,
		Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 20,
			subject_list: vec![
				("learn::alpha".to_owned(), 20),
				("learn::beta".to_owned(), 30),
			],
			minimum: 50,
		}
	);
	assert_eq!(
		text(&store, "anki/deck/learn/new_card.toml"),
		"easy_interval = 5\n"
	);
	let saved = load_base(&store).unwrap().setting;
	assert!(!saved.contains_key("deck/learn/new_card"));
	assert!(!saved["deck/learn/daily_limit"].contains_key("new_per_day_minimum"));
	assert_eq!(
		saved["deck/learn/daily_limit"]["new_per_day"],
		json!(50_i32)
	);
}

#[test]
fn parent_limit_failure_reports_repo_write_error() {
	let (directory, store) = store();
	fs::create_dir_all(directory.path().join("anki/deck/learn/daily_limit.toml")).unwrap();
	let anki = limit_map(20, 200);
	let collection = collection_with(anki.clone());
	let name_list = [FakeSubject::alpha().name(), FakeSubject::beta().name()];

	let error = run_step_with(&collection, &store, &name_list).unwrap_err();

	assert!(matches!(error, Error::Setting(setting::Error::Store(_))));
	assert_eq!(
		collection.settings(&ALPHA_BETA_DECKS).unwrap().setting,
		anki
	);
	assert_eq!(store.read_text(BASE_FILE).unwrap(), None);
}

#[test]
fn parent_limit_failure_reports_base_write_error() {
	let (directory, store, collection, name_list) = ready_parent_limits();
	store
		.write(
			"anki/deck/learn/daily_limit.toml",
			b"new_per_day = 20\nreview_per_day = 500\n",
		)
		.unwrap();
	let path = directory.path().join(BASE_FILE);
	let mut permission = fs::metadata(&path).unwrap().permissions();
	permission.set_readonly(true);
	fs::set_permissions(&path, permission).unwrap();

	let error = run_step_with(&collection, &store, &name_list).unwrap_err();

	assert!(matches!(error, Error::Setting(setting::Error::Store(_))));
	assert_eq!(
		collection.settings(&ALPHA_BETA_DECKS).unwrap().setting,
		with_scheduling(limit_map(50, 500), "fsrs", json!(true))
	);
	assert_eq!(
		text(&store, "anki/deck/learn/daily_limit.toml"),
		"new_per_day = 20\nreview_per_day = 500\n"
	);
}

#[test]
fn parent_limit_failure_keeps_conflict_marker() {
	let (_directory, store) = store();
	let initial = with_scheduling(limit_map(50, 500), "learn_ahead", json!(1_i32));
	let collection = collection_with(initial);
	let name_list = [FakeSubject::alpha().name(), FakeSubject::beta().name()];
	drop(run_step_with(&collection, &store, &name_list).unwrap());
	store.write(SCHEDULING_FILE, b"learn_ahead = 2\n").unwrap();
	store
		.write(
			"anki/deck/learn/daily_limit.toml",
			b"new_per_day = 20\nreview_per_day = 500\n",
		)
		.unwrap();
	let anki = with_scheduling(limit_map(50, 500), "learn_ahead", json!(3_i32));
	collection.seed_settings(anki.clone());

	let error = run_step_with(&collection, &store, &name_list).unwrap_err();

	assert_eq!(
		error,
		Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 20,
			subject_list: vec![
				("learn::alpha".to_owned(), 20),
				("learn::beta".to_owned(), 30),
			],
			minimum: 50,
		}
	);
	let scheduling_text = text(&store, SCHEDULING_FILE);
	assert!(
		scheduling_text
			.contains("<<<<<<< repo\nlearn_ahead = 2\n=======\nlearn_ahead = 3\n>>>>>>> anki")
	);
	assert_eq!(
		text(&store, "anki/deck/learn/daily_limit.toml"),
		"new_per_day = 20\nreview_per_day = 500\n"
	);
	let saved = load_base(&store).unwrap().setting;
	assert_eq!(saved[SCHEDULING]["learn_ahead"], json!(3_i32));
	assert_eq!(
		saved["deck/learn/daily_limit"]["new_per_day"],
		json!(50_i32)
	);
	assert_eq!(
		collection
			.settings(&["learn", "learn::alpha", "learn::beta"])
			.unwrap()
			.setting,
		anki
	);
}

fn onigiri_skip(key: &str) -> Vec<SkippedSetting> {
	vec![SkippedSetting {
		key: key.to_owned(),
		path: ONIGIRI.to_owned(),
		reason: NULL_INSIDE,
	}]
}

fn nested_null_anki() -> SettingMap {
	setting([
		(ONIGIRI, "onigiri_x", json!({"y": null})),
		(ONIGIRI, "onigiri_z", json!(2_i32)),
	])
}

#[test]
fn nested_null_key_skipped_rest_synced() {
	let (_directory, store) = store();
	let collection = collection_with(setting([(ONIGIRI, "onigiri_x", json!(1_i32))]));
	drop(run_step(&collection, &store).unwrap());
	collection.seed_settings(nested_null_anki());

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(text(&store, ONIGIRI_FILE), "onigiri_x = 1\nonigiri_z = 2\n");
	assert_eq!(
		load_base(&store).unwrap().setting,
		setting([
			(ONIGIRI, "onigiri_x", json!(1_i32)),
			(ONIGIRI, "onigiri_z", json!(2_i32)),
		])
	);
	assert_eq!(report.setting_skipped, onigiri_skip("onigiri_x"));
	assert_eq!(report.setting_pulled, pair(ONIGIRI, "onigiri_z"));
	assert_eq!(report.setting_pushed, no_pair());
}

#[test]
fn first_run_skips_nested_null_key() {
	let (_directory, store) = store();
	let collection = collection_with(nested_null_anki());

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(text(&store, ONIGIRI_FILE), "onigiri_z = 2\n");
	assert_eq!(report.setting_skipped, onigiri_skip("onigiri_x"));
}

#[test]
fn non_bare_key_skipped() {
	let (_directory, store) = store();
	let collection = collection_with(setting([
		(ONIGIRI, "onigiri x", json!(1_i32)),
		(ONIGIRI, "onigiri_z", json!(2_i32)),
	]));

	let report = run_step(&collection, &store).unwrap();

	assert_eq!(text(&store, ONIGIRI_FILE), "onigiri_z = 2\n");
	assert_eq!(
		report.setting_skipped,
		vec![SkippedSetting {
			key: "onigiri x".to_owned(),
			path: ONIGIRI.to_owned(),
			reason: NOT_BARE,
		}]
	);
}

#[test]
fn desktop_section_stays_out_of_the_shared_merge() {
	let (_directory, store) = store();
	store
		.write("anki/desktop/onigiri.toml", b"theme = \"vity\"\n")
		.unwrap();
	store.write(SCHEDULING_FILE, b"fsrs = true\n").unwrap();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));

	let report = run_step(&collection, &store).unwrap();
	let loaded = load_setting(&store).unwrap();

	assert_eq!(report.setting_pushed, no_pair());
	assert!(!text(&store, BASE_FILE).contains("desktop"));
	assert_eq!(
		loaded.desktop(),
		&setting([("desktop/onigiri", "theme", json!("vity"))])
	);
}

#[test]
fn desktop_only_repo_is_a_first_run_for_shared_sections() {
	let (_directory, store) = store();
	store
		.write("anki/desktop/onigiri.toml", b"theme = \"vity\"\n")
		.unwrap();
	let collection = collection_with(setting([(SCHEDULING, "fsrs", json!(true))]));

	let report = run_step(&collection, &store).unwrap();

	assert!(report.setting_written);
	assert_eq!(text(&store, SCHEDULING_FILE), "fsrs = true\n");
}
