extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{DesktopFile, DesktopRead, DesktopState, DesktopWrite};
use serde_json::{Value, json};
use setting::{NOT_BARE, SettingMap};
use store::Store;
use test_support::FakeDesktopFile;

use crate::desktop_step::sync_desktop;
use crate::error::Error;
use crate::report::{DesktopSkip, Report, SettingKey, SkippedSetting};
use crate::setting_step::load_setting;

const LEARN_FILE: &str = "anki/learn.toml";
const DESKTOP_FILE: &str = "anki/desktop/onigiri.toml";
const DESKTOP_PATH: &str = "desktop/onigiri";

struct FailingDesktop {
	read_fails: bool,
}

impl DesktopFile for FailingDesktop {
	fn desktop_setting(&self, _profile: &str) -> Result<DesktopRead, anki::Error> {
		if self.read_fails {
			return Err(anki::Error::Bridge("read".to_owned()));
		}
		Ok(DesktopRead {
			base: None,
			setting: BTreeMap::new(),
			state: DesktopState::Missing,
		})
	}

	fn set_desktop_setting(
		&self,
		_profile: &str,
		_write: &DesktopWrite,
	) -> Result<(), anki::Error> {
		Err(anki::Error::Bridge("write".to_owned()))
	}
}

fn store_with_profile() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	store
		.write(LEARN_FILE, b"desktop_profile = \"p\"\n")
		.unwrap();
	(directory, store)
}

fn section(value: Value) -> BTreeMap<String, Value> {
	serde_json::from_value(value).unwrap()
}

fn text(store: &Store) -> Option<String> {
	store.read_text(DESKTOP_FILE).unwrap()
}

fn key(name: &str) -> Vec<SettingKey> {
	vec![SettingKey {
		key: name.to_owned(),
		path: DESKTOP_PATH.to_owned(),
	}]
}

fn run_desktop(desktop: &dyn DesktopFile, store: &Store) -> Result<Report, Error> {
	let loaded = load_setting(store)?;
	let mut report = Report::default();
	sync_desktop(desktop, store, loaded.desktop(), &mut report)?;
	Ok(report)
}

#[test]
fn no_profile_skips_and_writes_nothing() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let desktop = FakeDesktopFile::new().with_file(section(json!({"theme": "vity"})));

	let report = run_desktop(&desktop, &store).unwrap();

	assert_eq!(report.desktop_skip, Some(DesktopSkip::NoProfile));
	assert_eq!(desktop.write_count(), 0);
	assert_eq!(text(&store), None);
}

#[test]
fn running_or_onigiri_sync_skips_and_leaves_repo() {
	for (state, skip) in [
		(DesktopState::Running, DesktopSkip::AnkiRunning),
		(DesktopState::OnigiriSync, DesktopSkip::OnigiriSync),
	] {
		let (_directory, store) = store_with_profile();
		store.write(DESKTOP_FILE, b"theme = \"mine\"\n").unwrap();
		let desktop = FakeDesktopFile::new()
			.with_file(section(json!({"theme": "vity", "own": 1_i32})))
			.with_state(state);

		let report = run_desktop(&desktop, &store).unwrap();

		assert_eq!(report.desktop_skip, Some(skip));
		assert_eq!(desktop.write_count(), 0);
		assert_eq!(text(&store).unwrap(), "theme = \"mine\"\n");
	}
}

#[test]
fn first_sync_with_empty_repo_pulls_the_file() {
	let (_directory, store) = store_with_profile();
	let desktop = FakeDesktopFile::new().with_file(section(json!({"theme": "vity"})));

	let report = run_desktop(&desktop, &store).unwrap();

	assert_eq!(text(&store).unwrap(), "theme = \"vity\"\n");
	assert_eq!(desktop.base(), Some(section(json!({"theme": "vity"}))));
	assert_eq!(report.setting_pulled, key("theme"));
	assert_eq!(report.setting_pushed, []);
}

#[test]
fn host_without_base_takes_repo_and_adds_its_own_keys() {
	let (_directory, store) = store_with_profile();
	store.write(DESKTOP_FILE, b"theme = \"vity\"\n").unwrap();
	let desktop =
		FakeDesktopFile::new().with_file(section(json!({"theme": "other", "own": 1_i32})));

	let report = run_desktop(&desktop, &store).unwrap();

	assert_eq!(
		desktop.file(),
		Some(section(json!({"theme": "vity", "own": 1_i32})))
	);
	assert_eq!(text(&store).unwrap(), "theme = \"vity\"\nown = 1\n");
	assert_eq!(report.setting_pushed, key("theme"));
	assert_eq!(report.setting_pulled, key("own"));
}

#[test]
fn missing_file_with_base_is_created_from_repo() {
	let (_directory, store) = store_with_profile();
	store.write(DESKTOP_FILE, b"theme = \"vity\"\n").unwrap();
	let desktop = FakeDesktopFile::new().with_base(section(json!({"theme": "vity", "old": 1_i32})));

	drop(run_desktop(&desktop, &store).unwrap());

	assert_eq!(desktop.file(), Some(section(json!({"theme": "vity"}))));
	assert_eq!(desktop.base(), Some(section(json!({"theme": "vity"}))));
	assert_eq!(text(&store).unwrap(), "theme = \"vity\"\n");
}

#[test]
fn key_deleted_from_repo_leaves_the_file() {
	let (_directory, store) = store_with_profile();
	store.write(DESKTOP_FILE, b"theme = \"vity\"\n").unwrap();
	let both = section(json!({"theme": "vity", "gone": 1_i32}));
	let desktop = FakeDesktopFile::new()
		.with_file(both.clone())
		.with_base(both);

	drop(run_desktop(&desktop, &store).unwrap());

	assert_eq!(desktop.file(), Some(section(json!({"theme": "vity"}))));
	assert_eq!(desktop.base(), Some(section(json!({"theme": "vity"}))));
}

#[test]
fn both_sides_changed_is_conflict_and_file_kept() {
	let (_directory, store) = store_with_profile();
	store.write(DESKTOP_FILE, b"theme = \"mine\"\n").unwrap();
	let desktop = FakeDesktopFile::new()
		.with_file(section(json!({"theme": "theirs"})))
		.with_base(section(json!({"theme": "old"})));

	let report = run_desktop(&desktop, &store).unwrap();

	assert!(text(&store).unwrap().contains("<<<<<<<"));
	assert_eq!(desktop.file(), Some(section(json!({"theme": "theirs"}))));
	assert_eq!(desktop.base(), Some(section(json!({"theme": "theirs"}))));
	assert_eq!(report.setting_conflict, key("theme"));
}

#[test]
fn repeat_with_nothing_changed_reports_nothing() {
	let (_directory, store) = store_with_profile();
	let desktop = FakeDesktopFile::new().with_file(section(json!({"theme": "vity"})));
	drop(run_desktop(&desktop, &store).unwrap());

	let report = run_desktop(&desktop, &store).unwrap();

	assert_eq!(report, Report::default());
}

#[test]
fn non_bare_file_key_is_skipped_and_rest_synced() {
	let (_directory, store) = store_with_profile();
	let desktop =
		FakeDesktopFile::new().with_file(section(json!({"bad key": 1_i32, "theme": "vity"})));

	let report = run_desktop(&desktop, &store).unwrap();

	assert_eq!(text(&store).unwrap(), "theme = \"vity\"\n");
	assert_eq!(
		report.setting_skipped,
		[SkippedSetting {
			key: "bad key".to_owned(),
			path: DESKTOP_PATH.to_owned(),
			reason: NOT_BARE,
		}]
	);
}

#[test]
fn bad_profile_read_and_write_errors_pass_through() {
	let (_directory, store) = store_with_profile();
	store.write(LEARN_FILE, b"desktop_profile = 1\n").unwrap();
	assert!(matches!(
		run_desktop(&FakeDesktopFile::new(), &store),
		Err(Error::Parse { file, message }) if file == LEARN_FILE && message == "desktop_profile: not a string"
	));
	store
		.write(LEARN_FILE, b"desktop_profile = \"p\"\n")
		.unwrap();
	for read_fails in [true, false] {
		assert!(matches!(
			run_desktop(&FailingDesktop { read_fails }, &store),
			Err(Error::Anki(anki::Error::Bridge(_)))
		));
	}
}

#[test]
fn invalid_repo_desktop_file_is_error() {
	let (_directory, store) = store_with_profile();
	store.write(DESKTOP_FILE, b"theme = \n").unwrap();

	let result = run_desktop(&FakeDesktopFile::new(), &store);

	assert!(matches!(result, Err(Error::Setting(_))));
}

#[test]
fn unwritable_repo_file_is_error_and_file_untouched() {
	let (_directory, store) = store_with_profile();
	store.write("anki/desktop", b"").unwrap();
	let desktop = FakeDesktopFile::new().with_file(section(json!({"theme": "vity"})));
	let mut report = Report::default();

	let result = sync_desktop(&desktop, &store, &SettingMap::new(), &mut report);

	assert!(matches!(result, Err(Error::Setting(_))));
	assert_eq!(desktop.write_count(), 0);
}
