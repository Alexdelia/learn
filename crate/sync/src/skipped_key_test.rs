use serde_json::{Value, json};
use setting::{NULL_INSIDE, SettingMap};

use crate::report::SkippedSetting;
use crate::skipped_key::{keep_skipped_base, take_skipped, without_skipped};

const PATH: &str = "collection/onigiri";

fn section(entry_list: &[(&str, Value)]) -> SettingMap {
	let mut map = SettingMap::new();
	let target = map.entry(PATH.to_owned()).or_default();
	for entry in entry_list {
		let _previous = target.insert(entry.0.to_owned(), entry.1.clone());
	}
	map
}

fn skipped_x() -> Vec<SkippedSetting> {
	vec![SkippedSetting {
		key: "x".to_owned(),
		path: PATH.to_owned(),
		reason: NULL_INSIDE,
	}]
}

#[test]
fn take_skipped_removes_and_names_unwritable_key() {
	let mut anki = section(&[("x", json!([null])), ("y", json!(1_i32))]);

	let skipped = take_skipped(&mut anki);

	assert_eq!(skipped, skipped_x());
	assert_eq!(anki, section(&[("y", json!(1_i32))]));
}

#[test]
fn without_skipped_drops_the_key_and_ignores_missing_path() {
	let repo = section(&[("x", json!(1_i32)), ("y", json!(2_i32))]);

	assert_eq!(
		without_skipped(&repo, &skipped_x()),
		section(&[("y", json!(2_i32))])
	);
	assert_eq!(
		without_skipped(&SettingMap::new(), &skipped_x()),
		SettingMap::new()
	);
}

#[test]
fn keep_skipped_base_restores_previous_value_only() {
	let mut base = SettingMap::new();
	keep_skipped_base(&mut base, &section(&[("x", json!(1_i32))]), &skipped_x());
	assert_eq!(base, section(&[("x", json!(1_i32))]));

	let mut untouched = SettingMap::new();
	keep_skipped_base(&mut untouched, &SettingMap::new(), &skipped_x());
	assert_eq!(untouched, SettingMap::new());
}
