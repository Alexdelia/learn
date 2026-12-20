extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{DesktopFile as _, DesktopState, DesktopWrite};
use serde_json::{Value, json};

use crate::FakeDesktopFile;

const PROFILE: &str = "p";

fn map(value: Value) -> BTreeMap<String, Value> {
	serde_json::from_value(value).unwrap()
}

fn write(change: Value, base: Value) -> DesktopWrite {
	DesktopWrite {
		base: map(base),
		change: map(change),
	}
}

#[test]
fn new_fake_reads_missing() {
	let read = FakeDesktopFile::new().desktop_setting(PROFILE).unwrap();
	assert_eq!(read.state, DesktopState::Missing);
	assert_eq!(read.setting, BTreeMap::new());
	assert_eq!(read.base, None);
}

#[test]
fn set_creates_file_and_stores_base() {
	let fake = FakeDesktopFile::new();
	fake.set_desktop_setting(PROFILE, &write(json!({"a": 1_i32}), json!({"a": 1_i32})))
		.unwrap();

	let read = fake.desktop_setting(PROFILE).unwrap();

	assert_eq!(read.state, DesktopState::Ready);
	assert_eq!(read.setting, map(json!({"a": 1_i32})));
	assert_eq!(read.base, Some(map(json!({"a": 1_i32}))));
	assert_eq!(fake.write_count(), 1);
}

#[test]
fn null_in_change_removes_the_key() {
	let fake = FakeDesktopFile::new().with_file(map(json!({"a": 1_i32, "b": 2_i32})));
	fake.set_desktop_setting(PROFILE, &write(json!({"a": null}), json!({})))
		.unwrap();
	assert_eq!(fake.file(), Some(map(json!({"b": 2_i32}))));
	assert_eq!(fake.base(), Some(BTreeMap::new()));
}

#[test]
fn forced_state_reads_that_state_and_base() {
	let fake = FakeDesktopFile::new()
		.with_file(map(json!({"a": 1_i32})))
		.with_base(map(json!({"a": 0_i32})))
		.with_state(DesktopState::Running);
	let read = fake.desktop_setting(PROFILE).unwrap();
	assert_eq!(read.state, DesktopState::Running);
	assert_eq!(read.base, Some(map(json!({"a": 0_i32}))));
}
