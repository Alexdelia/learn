use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use anki::Collection as _;
use chemistry::Chemistry;
use jiff::civil::{Date, date};
use jiff::tz::TimeZone;
use process::Output;
use serde_json::json;
use setting::{Base, SettingMap, load_base, save_base};
use store::Store;
use subject::Subject as _;
use test_support::{FakeClock, FakeCollection, FakeRunner};

use crate::error::Error;
use crate::optimize_step::{optimize, optimize_when_due};
use crate::report::{FsrsOutcome, Report, SettingKey, render_report};
use crate::run::{Synced, World};

const FSRS_FILE: &str = "anki/deck/chemistry/fsrs.toml";
const FSRS_PATH: &str = "deck/chemistry/fsrs";
const GIT_STATUS: &str = "git status --porcelain --untracked-files=all -- chemistry anki";
const FIT: [f64; 2] = [0.5, 1.5];

fn today() -> Date {
	date(2026, 12, 5)
}

fn store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn base_setting(fsrs: bool) -> SettingMap {
	SettingMap::from([
		(
			"collection/scheduling".to_owned(),
			[("fsrs".to_owned(), json!(fsrs))].into(),
		),
		(
			FSRS_PATH.to_owned(),
			[
				("desired_retention".to_owned(), json!(0.9_f64)),
				("weight".to_owned(), json!([])),
			]
			.into(),
		),
	])
}

fn seed(store: &Store, fsrs: bool, last_fit: Option<Date>) {
	save_base(
		store,
		&Base {
			last_fit,
			setting: base_setting(fsrs),
		},
	)
	.unwrap();
	store
		.write(FSRS_FILE, b"desired_retention = 0.9\nweight = []\n")
		.unwrap();
}

fn fitting_collection() -> FakeCollection {
	let collection = FakeCollection::new();
	collection.seed_fsrs_fit(FIT.to_vec());
	collection
}

fn step(collection: &FakeCollection, store: &Store, report: &mut Report) -> Result<(), Error> {
	optimize_when_due(collection, store, today(), 30, report, &Chemistry.name())
}

fn fsrs_of(store: &Store) -> Option<FsrsOutcome> {
	let mut report = Report::default();
	step(&fitting_collection(), store, &mut report).unwrap();
	report.fsrs
}

#[test]
fn optimize_due_after_30_days() {
	let (_directory, store) = store();
	seed(&store, true, Some(date(2026, 11, 5)));

	assert_eq!(fsrs_of(&store), Some(FsrsOutcome::Optimized));
}

#[test]
fn optimize_not_due_before() {
	let (_directory, store) = store();
	seed(&store, true, Some(date(2026, 11, 6)));
	let collection = fitting_collection();
	let mut report = Report::default();

	step(&collection, &store, &mut report).unwrap();

	assert_eq!(report, Report::default());
	assert_eq!(collection.optimize_count(), 0);
}

#[test]
fn optimize_due_when_never_fitted() {
	let (_directory, store) = store();
	seed(&store, true, None);

	assert_eq!(fsrs_of(&store), Some(FsrsOutcome::Optimized));
}

#[test]
fn optimize_follows_given_interval() {
	let (_directory, store) = store();
	seed(&store, true, Some(date(2026, 11, 28)));
	let mut report = Report::default();

	optimize_when_due(
		&fitting_collection(),
		&store,
		today(),
		7,
		&mut report,
		&Chemistry.name(),
	)
	.unwrap();

	assert_eq!(report.fsrs, Some(FsrsOutcome::Optimized));
}

#[test]
fn optimize_off_when_fsrs_off() {
	let (_directory, store) = store();
	seed(&store, false, None);

	assert_eq!(fsrs_of(&store), None);
}

#[test]
fn optimize_off_without_base() {
	let (_directory, store) = store();

	assert_eq!(fsrs_of(&store), None);
}

#[test]
fn optimize_writes_weight_to_repo_and_base() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();

	step(&collection, &store, &mut Report::default()).unwrap();

	assert_eq!(
		store.read_text(FSRS_FILE).unwrap().unwrap(),
		"desired_retention = 0.9\nweight = [0.5, 1.5]\n"
	);
	let base = load_base(&store).unwrap();
	assert_eq!(base.last_fit, Some(today()));
	assert_eq!(base.setting[FSRS_PATH]["weight"], json!(FIT));
	assert_eq!(base.setting[FSRS_PATH]["desired_retention"], json!(0.9_f64));
	assert_eq!(
		collection.settings(&["learn::chemistry"]).unwrap().setting[FSRS_PATH]["weight"],
		json!(FIT)
	);
}

#[test]
fn optimize_declined_records_last_fit_and_keeps_weight() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let mut report = Report::default();

	step(&FakeCollection::new(), &store, &mut report).unwrap();

	assert_eq!(report.fsrs, Some(FsrsOutcome::TooFewReviews));
	let base = load_base(&store).unwrap();
	assert_eq!(base.last_fit, Some(today()));
	assert_eq!(base.setting, base_setting(true));
	assert_eq!(
		store.read_text(FSRS_FILE).unwrap().unwrap(),
		"desired_retention = 0.9\nweight = []\n"
	);
}

fn unchanged_collection() -> FakeCollection {
	let collection = fitting_collection();
	collection.seed_settings(SettingMap::from([(
		FSRS_PATH.to_owned(),
		[("weight".to_owned(), json!(FIT))].into(),
	)]));
	collection
}

#[test]
fn optimize_unchanged_records_last_fit_and_keeps_weight() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let mut report = Report::default();

	step(&unchanged_collection(), &store, &mut report).unwrap();

	assert_eq!(report.fsrs, Some(FsrsOutcome::Unchanged));
	let base = load_base(&store).unwrap();
	assert_eq!(base.last_fit, Some(today()));
	assert_eq!(base.setting, base_setting(true));
	assert_eq!(
		store.read_text(FSRS_FILE).unwrap().unwrap(),
		"desired_retention = 0.9\nweight = []\n"
	);
}

#[test]
fn unchanged_and_declined_are_not_due_next_day() {
	for collection in [FakeCollection::new(), unchanged_collection()] {
		let (_directory, store) = store();
		seed(&store, true, None);
		step(&collection, &store, &mut Report::default()).unwrap();
		let tomorrow = today().tomorrow().unwrap();
		let mut report = Report::default();

		optimize_when_due(
			&collection,
			&store,
			tomorrow,
			30,
			&mut report,
			&Chemistry.name(),
		)
		.unwrap();

		assert_eq!(report.fsrs, None);
		assert_eq!(collection.optimize_count(), 1);
	}
}

#[test]
fn optimize_skipped_on_fsrs_conflict() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();
	let mut report = Report {
		setting_conflict: vec![SettingKey {
			key: "desired_retention".to_owned(),
			path: FSRS_PATH.to_owned(),
		}],
		..Report::default()
	};

	step(&collection, &store, &mut report).unwrap();

	assert_eq!(report.fsrs, Some(FsrsOutcome::Conflict));
	assert_eq!(collection.optimize_count(), 0);
}

#[test]
fn optimize_runs_with_conflict_elsewhere() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let mut report = Report {
		setting_conflict: vec![SettingKey {
			key: "rollover".to_owned(),
			path: "collection/scheduling".to_owned(),
		}],
		..Report::default()
	};

	step(&fitting_collection(), &store, &mut report).unwrap();

	assert_eq!(report.fsrs, Some(FsrsOutcome::Optimized));
}

#[test]
fn optimize_failure_is_error() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();
	collection.fail_call("optimize_fsrs", 0);

	let result = step(&collection, &store, &mut Report::default());

	assert!(matches!(result, Err(Error::Anki(_))));
}

#[test]
fn fsrs_lines_render() {
	for (outcome, line) in [
		(FsrsOutcome::Optimized, "FSRS optimized\n"),
		(
			FsrsOutcome::Unchanged,
			"FSRS optimized: weights unchanged\n",
		),
		(
			FsrsOutcome::TooFewReviews,
			"FSRS optimize skipped: too few reviews\n",
		),
		(
			FsrsOutcome::Conflict,
			"FSRS optimize skipped: resolve the conflict in anki/deck/chemistry/fsrs.toml first\n",
		),
	] {
		let report = Report {
			fsrs: Some(outcome),
			..Report::default()
		};
		assert_eq!(render_report(&report, &Chemistry.name()), line);
	}
}

fn runner(stdout: &str) -> FakeRunner {
	let runner = FakeRunner::new();
	runner.respond(
		GIT_STATUS,
		Output {
			success: true,
			stdout: stdout.to_owned(),
			stderr: String::new(),
		},
	);
	runner
}

fn clock() -> FakeClock {
	FakeClock::at(
		today()
			.at(12, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn optimize_on(
	store: &Store,
	collection: &FakeCollection,
	runner: &FakeRunner,
) -> Result<Synced, Error> {
	let clock = clock();
	optimize(&World {
		clock: &clock,
		collection,
		repo_root: Path::new("/repo"),
		runner,
		setting_store: store,
		store,
		subject: &Chemistry,
	})
}

#[test]
fn learn_optimize_syncs_fits_and_syncs_whatever_fsrs_flag() {
	let (_directory, store) = store();
	seed(&store, false, Some(today()));
	let collection = fitting_collection();

	let synced = optimize_on(&store, &collection, &runner("")).unwrap();

	assert_eq!(synced.final_sync, Ok(()));
	assert_eq!(synced.report.fsrs, Some(FsrsOutcome::Optimized));
	assert_eq!(collection.sync_count(), 2);
	assert_eq!(
		load_base(&store).unwrap().setting[FSRS_PATH]["weight"],
		json!(FIT)
	);
}

#[test]
fn learn_optimize_stops_on_dirty_tree() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();

	let result = optimize_on(&store, &collection, &runner(" M anki/synced.toml\n"));

	assert!(matches!(result, Err(Error::Dirty(_))));
	assert_eq!(collection.sync_count(), 0);
}

#[test]
fn learn_optimize_stops_on_marker_before_sync() {
	let (_directory, store) = store();
	seed(&store, true, None);
	store
		.write(
			FSRS_FILE,
			b"<<<<<<< repo\nweight = []\n=======\nweight = [1]\n>>>>>>> anki\n",
		)
		.unwrap();
	let collection = fitting_collection();

	let result = optimize_on(&store, &collection, &runner(""));

	assert_eq!(
		result.unwrap_err().to_string(),
		format!("resolve the conflict in {FSRS_FILE}")
	);
	assert_eq!(collection.sync_count(), 0);
	assert_eq!(collection.optimize_count(), 0);
}

#[test]
fn learn_optimize_first_sync_failure_stops() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();
	collection.fail_call("sync", 0);

	let result = optimize_on(&store, &collection, &runner(""));

	assert!(matches!(result, Err(Error::Anki(_))));
	assert_eq!(collection.optimize_count(), 0);
}

#[test]
fn learn_optimize_keeps_final_sync_failure() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();
	collection.fail_call("sync", 1);

	let synced = optimize_on(&store, &collection, &runner("")).unwrap();

	assert!(matches!(synced.final_sync, Err(Error::Anki(_))));
	assert_eq!(synced.report.fsrs, Some(FsrsOutcome::Optimized));
}

#[test]
fn learn_optimize_declined_reports_it() {
	let (_directory, store) = store();
	seed(&store, true, None);

	let synced = optimize_on(&store, &FakeCollection::new(), &runner("")).unwrap();

	assert_eq!(synced.report.fsrs, Some(FsrsOutcome::TooFewReviews));
}

#[test]
fn optimize_bad_base_is_error() {
	let (_directory, store) = store();
	store.write("anki/synced.toml", b"last_fit = 3\n").unwrap();

	let result = step(&fitting_collection(), &store, &mut Report::default());

	assert!(matches!(result, Err(Error::Setting(_))));
}

#[test]
fn optimize_unparsable_fsrs_file_is_error() {
	let (_directory, store) = store();
	seed(&store, true, None);
	store.write(FSRS_FILE, b"weight = \n").unwrap();

	let result = step(&fitting_collection(), &store, &mut Report::default());

	assert!(matches!(result, Err(Error::Setting(_))));
}

#[test]
fn optimize_unwritable_base_is_error() {
	let (directory, store) = store();
	seed(&store, true, None);
	let base_file = directory.path().join("anki/synced.toml");
	fs::set_permissions(&base_file, Permissions::from_mode(0o444)).unwrap();

	let result = step(&fitting_collection(), &store, &mut Report::default());

	fs::set_permissions(&base_file, Permissions::from_mode(0o644)).unwrap();
	assert!(matches!(result, Err(Error::Setting(_))));
}

#[test]
fn learn_optimize_bad_base_stops_before_sync() {
	let (_directory, store) = store();
	store.write("anki/synced.toml", b"last_fit = 3\n").unwrap();
	let collection = fitting_collection();

	let result = optimize_on(&store, &collection, &runner(""));

	assert!(matches!(result, Err(Error::Setting(_))));
	assert_eq!(collection.sync_count(), 0);
}

#[test]
fn learn_optimize_fit_failure_is_error() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();
	collection.fail_call("optimize_fsrs", 0);

	let result = optimize_on(&store, &collection, &runner(""));

	assert!(matches!(result, Err(Error::Anki(_))));
	assert_eq!(collection.sync_count(), 1);
}

#[test]
fn learn_optimize_stops_on_weight_edit_not_yet_synced() {
	let (_directory, store) = store();
	seed(&store, true, None);
	store
		.write(FSRS_FILE, b"desired_retention = 0.9\nweight = [1.0]\n")
		.unwrap();
	let collection = fitting_collection();

	let result = optimize_on(&store, &collection, &runner(""));

	assert_eq!(
		result.unwrap_err().to_string(),
		format!("{FSRS_FILE}: weight changed since the last sync: run learn sync first")
	);
	assert_eq!(collection.sync_count(), 0);
	assert_eq!(collection.optimize_count(), 0);
	assert_eq!(
		store.read_text(FSRS_FILE).unwrap().unwrap(),
		"desired_retention = 0.9\nweight = [1.0]\n"
	);
}

#[test]
fn learn_optimize_runs_when_weight_equal_in_meaning() {
	let (_directory, store) = store();
	seed(&store, true, None);
	save_base(
		&store,
		&Base {
			last_fit: None,
			setting: SettingMap::from([(
				FSRS_PATH.to_owned(),
				[("weight".to_owned(), json!([1_i32]))].into(),
			)]),
		},
	)
	.unwrap();
	store.write(FSRS_FILE, b"weight = [1.0]\n").unwrap();

	let synced = optimize_on(&store, &fitting_collection(), &runner("")).unwrap();

	assert_eq!(synced.report.fsrs, Some(FsrsOutcome::Optimized));
}

#[test]
fn learn_optimize_stops_when_weight_key_removed_from_repo() {
	let (_directory, store) = store();
	seed(&store, true, None);
	store
		.write(FSRS_FILE, b"desired_retention = 0.9\n")
		.unwrap();
	let collection = fitting_collection();

	let result = optimize_on(&store, &collection, &runner(""));

	assert_eq!(
		result.unwrap_err(),
		Error::UnsyncedEdit {
			file: FSRS_FILE.to_owned(),
			key: "weight".to_owned(),
		}
	);
	assert_eq!(collection.sync_count(), 0);
}

#[test]
fn learn_optimize_runs_without_anki_dir() {
	let (_directory, store) = store();

	let synced = optimize_on(&store, &fitting_collection(), &runner("")).unwrap();

	assert_eq!(synced.report.fsrs, Some(FsrsOutcome::Optimized));
}

#[test]
fn learn_optimize_runs_when_no_side_has_weight() {
	let (_directory, store) = store();
	store
		.write("anki/collection/scheduling.toml", b"fsrs = true\n")
		.unwrap();

	let synced = optimize_on(&store, &fitting_collection(), &runner("")).unwrap();

	assert_eq!(synced.report.fsrs, Some(FsrsOutcome::Optimized));
}

#[test]
fn learn_optimize_reports_deck_moved_back() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();
	collection.move_off_own_preset("learn::chemistry", "Default");

	let synced = optimize_on(&store, &collection, &runner("")).unwrap();

	assert_eq!(
		render_report(&synced.report, &Chemistry.name()),
		"learn::chemistry moved back to its own preset from Default\nFSRS optimized\n"
	);
}

#[test]
fn learn_optimize_settings_failure_stops_before_fit() {
	let (_directory, store) = store();
	seed(&store, true, None);
	let collection = fitting_collection();
	collection.fail_call("settings", 0);

	let result = optimize_on(&store, &collection, &runner(""));

	assert!(matches!(result, Err(Error::Anki(_))));
	assert_eq!(collection.optimize_count(), 0);
}
