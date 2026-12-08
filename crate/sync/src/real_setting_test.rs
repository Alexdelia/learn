use std::path::Path;

use serde_json::{Value, json};
use setting::{SettingMap, load_repo};
use store::Store;
use toml_edit::DocumentMut;

use crate::optimize_interval::optimize_every_days;

fn repo_store() -> Store {
	Store::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn repo_setting() -> SettingMap {
	load_repo(&repo_store()).unwrap().unwrap()
}

fn value<'setting>(setting: &'setting SettingMap, path: &str, key: &str) -> &'setting Value {
	setting.get(path).unwrap().get(key).unwrap()
}

#[test]
fn real_setting_turns_fsrs_on() {
	let setting = repo_setting();
	assert_eq!(
		value(&setting, "collection/scheduling", "fsrs"),
		&json!(true)
	);
}

#[test]
fn real_chemistry_deck_keeps_retention_and_leech_tag() {
	let setting = repo_setting();
	assert_eq!(
		value(&setting, "deck/chemistry/fsrs", "desired_retention"),
		&json!(0.9_f64)
	);
	assert_eq!(
		value(&setting, "deck/chemistry/lapse", "leech_action"),
		&json!("tag")
	);
}

#[test]
fn real_chemistry_deck_buries_every_sibling() {
	let setting = repo_setting();
	for key in ["bury_interday", "bury_new", "bury_review"] {
		assert_eq!(
			value(&setting, "deck/chemistry/burying", key),
			&json!(true),
			"{key}"
		);
	}
}

#[test]
fn real_learn_file_sets_optimize_every_30_days() {
	let store = repo_store();
	let text = store.read_text("anki/learn.toml").unwrap().unwrap();
	let document: DocumentMut = text.parse().unwrap();
	assert_eq!(document["optimize_every_days"].as_integer(), Some(30));
	assert_eq!(optimize_every_days(&store), Ok(30));
}
