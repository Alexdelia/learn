use jiff::civil::date;
use serde_json::json;

use crate::base::{Base, load_base, save_base};
use crate::error::Error;
use crate::section::SettingMap;
use crate::test_support::{error_text, int};

fn store() -> (tempfile::TempDir, store::Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = store::Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn setting() -> SettingMap {
	SettingMap::from([
		(
			"collection/scheduling".to_owned(),
			[("fsrs".to_owned(), json!(true))].into(),
		),
		(
			"deck/chemistry/lapse".to_owned(),
			[
				("relearning_step".to_owned(), json!(["10m"])),
				("leech_threshold".to_owned(), int(8)),
			]
			.into(),
		),
	])
}

#[test]
fn absent_base_is_empty() {
	let (_directory, store) = store();

	assert_eq!(load_base(&store).unwrap(), Base::default());
}

#[test]
fn base_round_trips_last_fit() {
	let (_directory, store) = store();
	let base = Base {
		last_fit: Some(date(2026, 12, 1)),
		setting: setting(),
	};

	save_base(&store, &base).unwrap();

	assert_eq!(load_base(&store).unwrap(), base);
}

#[test]
fn base_round_trips_without_last_fit() {
	let (_directory, store) = store();
	let base = Base {
		last_fit: None,
		setting: setting(),
	};

	save_base(&store, &base).unwrap();

	assert_eq!(load_base(&store).unwrap(), base);
}

#[test]
fn saved_base_is_one_table_per_section() {
	let (_directory, store) = store();
	let base = Base {
		last_fit: Some(date(2026, 12, 1)),
		setting: setting(),
	};

	save_base(&store, &base).unwrap();

	assert_eq!(
		store.read_text("anki/synced.toml").unwrap().unwrap(),
		"last_fit = \"2026-12-01\"\n\
		\n\
		[\"collection/scheduling\"]\n\
		fsrs = true\n\
		\n\
		[\"deck/chemistry/lapse\"]\n\
		leech_threshold = 8\n\
		relearning_step = [\"10m\"]\n"
	);
}

#[test]
fn null_and_empty_section_are_not_saved() {
	let (_directory, store) = store();
	let base = Base {
		last_fit: None,
		setting: SettingMap::from([
			(
				"deck/chemistry/daily_limit".to_owned(),
				[("this_deck_new_per_day".to_owned(), json!(null))].into(),
			),
			("deck/chemistry/burying".to_owned(), [].into()),
		]),
	};

	save_base(&store, &base).unwrap();

	assert_eq!(load_base(&store).unwrap(), Base::default());
}

#[test]
fn invalid_toml_is_parse_error() {
	let (_directory, store) = store();
	store.write("anki/synced.toml", b"a = ").unwrap();

	assert!(error_text(load_base(&store)).starts_with("anki/synced.toml: "));
}

#[test]
fn bad_last_fit_is_parse_error() {
	let (_directory, store) = store();
	store
		.write("anki/synced.toml", b"last_fit = \"yesterday\"\n")
		.unwrap();

	assert!(error_text(load_base(&store)).starts_with("anki/synced.toml: "));
}

#[test]
fn last_fit_not_a_string_is_parse_error() {
	let (_directory, store) = store();
	store.write("anki/synced.toml", b"last_fit = 5\n").unwrap();

	assert!(error_text(load_base(&store)).starts_with("anki/synced.toml: "));
}

#[test]
fn key_outside_a_table_is_parse_error() {
	let (_directory, store) = store();
	store.write("anki/synced.toml", b"fsrs = true\n").unwrap();

	assert_eq!(
		error_text(load_base(&store)),
		"anki/synced.toml: fsrs: not a table"
	);
}

#[test]
fn undecodable_base_is_store_error() {
	let (_directory, store) = store();
	store.write("anki/synced.toml", &[0xff, 0xfe]).unwrap();

	assert!(matches!(load_base(&store), Err(Error::Store(_))));
}

#[test]
fn unwritable_base_is_store_error() {
	let (_directory, store) = store();
	store.write("anki", b"").unwrap();

	assert!(matches!(
		save_base(&store, &Base::default()),
		Err(Error::Store(_))
	));
}

#[test]
fn null_inside_a_list_is_not_saved() {
	let (_directory, store) = store();
	let base = Base {
		last_fit: None,
		setting: SettingMap::from([(
			"deck/chemistry/lapse".to_owned(),
			[("relearning_step".to_owned(), json!(["10m", null]))].into(),
		)]),
	};

	assert_eq!(
		save_base(&store, &base),
		Err(Error::NullInside("relearning_step".to_owned()))
	);
}
