use serde_json::Value;

use crate::repo_first::repo_first;
use crate::section::SettingMap;
use crate::test_support::int;

const PATH: &str = "desktop/onigiri";

fn section<const COUNT: usize>(entry_list: [(&str, Value); COUNT]) -> SettingMap {
	SettingMap::from([(
		PATH.to_owned(),
		entry_list
			.into_iter()
			.map(|(key, value)| (key.to_owned(), value))
			.collect(),
	)])
}

#[test]
fn repo_wins_every_key_and_file_fills_the_rest() {
	let repo = section([("a", int(1)), ("b", int(2))]);
	let file = section([("a", int(9)), ("c", int(3))]);

	let merged = repo_first(&repo, &file);

	assert_eq!(merged.to_anki, section([("a", int(1)), ("b", int(2))]));
	assert_eq!(merged.to_repo, section([("c", int(3))]));
	assert_eq!(
		merged.base,
		section([("a", int(1)), ("b", int(2)), ("c", int(3))])
	);
	assert_eq!(merged.conflict, []);
}

#[test]
fn key_equal_on_both_sides_moves_nowhere() {
	let both = section([("a", int(1))]);

	let merged = repo_first(&both, &both);

	assert_eq!(merged.to_anki, SettingMap::new());
	assert_eq!(merged.to_repo, SettingMap::new());
	assert_eq!(merged.base, both);
}

#[test]
fn null_values_are_not_keys() {
	let merged = repo_first(
		&section([("a", Value::Null)]),
		&section([("b", Value::Null)]),
	);

	assert_eq!(merged.to_anki, SettingMap::new());
	assert_eq!(merged.to_repo, SettingMap::new());
	assert_eq!(merged.base, SettingMap::new());
}
