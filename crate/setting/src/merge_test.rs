use serde_json::{Value, json};

use crate::merge::{Merged, first_run, merge};
use crate::section::{Conflict, SettingMap};
use crate::test_support::{float, int};

const PATH: &str = "deck/chemistry/daily_limit";
const KEY: &str = "new_per_day";

fn one(value: Value) -> SettingMap {
	SettingMap::from([(PATH.to_owned(), [(KEY.to_owned(), value)].into())])
}

fn empty() -> SettingMap {
	SettingMap::new()
}

#[test]
fn merge_same_same_does_nothing() {
	let merged = merge(&one(int(20)), &one(int(20)), &one(int(20)));

	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.to_repo, empty());
	assert_eq!(merged.conflict, []);
	assert_eq!(merged.base, one(int(20)));
}

#[test]
fn merge_repo_changed_sets_anki() {
	let merged = merge(&one(int(30)), &one(int(20)), &one(int(20)));

	assert_eq!(merged.to_anki, one(int(30)));
	assert_eq!(merged.to_repo, empty());
	assert_eq!(merged.conflict, []);
	assert_eq!(merged.base, one(int(30)));
}

#[test]
fn merge_anki_changed_writes_repo() {
	let merged = merge(&one(int(20)), &one(int(20)), &one(int(25)));

	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.to_repo, one(int(25)));
	assert_eq!(merged.conflict, []);
	assert_eq!(merged.base, one(int(25)));
}

#[test]
fn merge_both_equal_records() {
	let merged = merge(&one(int(30)), &one(int(20)), &one(int(30)));

	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.to_repo, empty());
	assert_eq!(merged.conflict, []);
	assert_eq!(merged.base, one(int(30)));
}

#[test]
fn merge_both_different_conflicts() {
	let merged = merge(&one(int(30)), &one(int(20)), &one(int(25)));

	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.to_repo, empty());
	assert_eq!(
		merged.conflict,
		[Conflict {
			anki: int(25),
			key: KEY.to_owned(),
			path: PATH.to_owned(),
			repo: int(30),
		}]
	);
}

#[test]
fn merge_treats_int_and_equal_float_as_same() {
	let merged = merge(&one(int(20)), &one(int(20)), &one(float(20.0)));

	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.to_repo, empty());
	assert_eq!(merged.conflict, []);
	assert_eq!(merged.base, one(int(20)));
}

#[test]
fn merge_float_in_base_and_int_in_repo_is_unchanged_repo() {
	let merged = merge(&one(int(20)), &one(float(20.0)), &one(float(25.0)));

	assert_eq!(merged.to_repo, one(float(25.0)));
	assert_eq!(merged.conflict, []);
}

#[test]
fn merge_equal_float_and_int_agree_without_conflict() {
	let merged = merge(&one(int(30)), &one(int(20)), &one(float(30.0)));

	assert_eq!(merged.conflict, []);
	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.to_repo, empty());
}

#[test]
fn merge_new_repo_key_with_no_base_sets_anki() {
	let merged = merge(&one(int(30)), &empty(), &one(json!(null)));

	assert_eq!(merged.to_anki, one(int(30)));
	assert_eq!(merged.base, one(int(30)));
}

#[test]
fn merge_equal_unset_on_both_sides_drops_base_key() {
	let merged = merge(&one(json!(null)), &one(int(5)), &one(json!(null)));

	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.to_repo, empty());
	assert_eq!(merged.base, empty());
}

#[test]
fn merge_keeps_each_section_apart() {
	let repo = SettingMap::from([
		("a".to_owned(), [("k".to_owned(), int(1))].into()),
		("b".to_owned(), [("k".to_owned(), int(2))].into()),
	]);
	let base = SettingMap::from([
		("a".to_owned(), [("k".to_owned(), int(1))].into()),
		("b".to_owned(), [("k".to_owned(), int(2))].into()),
	]);
	let anki = SettingMap::from([
		("a".to_owned(), [("k".to_owned(), int(9))].into()),
		("b".to_owned(), [("k".to_owned(), int(2))].into()),
	]);

	let merged = merge(&repo, &base, &anki);

	assert_eq!(
		merged.to_repo,
		SettingMap::from([("a".to_owned(), [("k".to_owned(), int(9))].into())])
	);
}

#[test]
fn merge_unset_in_anki_keeps_other_base_keys_of_the_section() {
	let section = |first: Value, second: Value| {
		SettingMap::from([(
			PATH.to_owned(),
			[("first".to_owned(), first), ("second".to_owned(), second)].into(),
		)])
	};

	let merged = merge(
		&section(int(1), int(2)),
		&section(int(1), int(2)),
		&section(Value::Null, int(2)),
	);

	assert_eq!(
		merged.base,
		SettingMap::from([(PATH.to_owned(), [("second".to_owned(), int(2))].into())])
	);
}

#[test]
fn conflict_sets_base_to_anki_value() {
	let merged = merge(&one(int(30)), &one(int(20)), &one(int(25)));

	assert_eq!(merged.base, one(int(25)));
}

#[test]
fn conflict_resolved_to_repo_pushes_next_run() {
	let first = merge(&one(int(30)), &one(int(20)), &one(int(25)));

	let next = merge(&one(int(30)), &first.base, &one(int(25)));

	assert_eq!(next.to_anki, one(int(30)));
	assert_eq!(next.conflict, []);
}

#[test]
fn conflict_resolved_to_anki_is_same_next_run() {
	let first = merge(&one(int(30)), &one(int(20)), &one(int(25)));

	let next = merge(&one(int(25)), &first.base, &one(int(25)));

	assert_eq!(next.to_anki, empty());
	assert_eq!(next.to_repo, empty());
	assert_eq!(next.conflict, []);
}

#[test]
fn conflict_with_anki_unset_clears_base() {
	let merged = merge(&one(int(30)), &one(int(5)), &one(Value::Null));

	assert_eq!(merged.conflict[0].anki, Value::Null);
	assert_eq!(merged.base, empty());
}

#[test]
fn repo_removed_key_unsets_in_anki() {
	let merged = merge(&empty(), &one(int(20)), &one(int(20)));

	assert_eq!(merged.to_anki, one(Value::Null));
	assert_eq!(merged.to_repo, empty());
	assert_eq!(merged.conflict, []);
	assert_eq!(merged.base, empty());
}

#[test]
fn repo_missing_section_unsets_in_anki() {
	let other = SettingMap::from([("other".to_owned(), [("k".to_owned(), int(1))].into())]);

	let mut base = one(int(20));
	base.extend(other.clone());
	let mut anki = one(int(20));
	anki.extend(other.clone());

	let merged = merge(&other, &base, &anki);

	assert_eq!(merged.to_anki, one(Value::Null));
}

#[test]
fn anki_unset_removes_repo_key() {
	let merged = merge(&one(int(5)), &one(int(5)), &one(Value::Null));

	assert_eq!(merged.to_repo, one(Value::Null));
	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.base, empty());
}

#[test]
fn anki_missing_key_counts_as_unset() {
	let merged = merge(&one(int(20)), &one(int(20)), &empty());

	assert_eq!(merged.to_repo, one(Value::Null));
	assert_eq!(merged.base, empty());
}

#[test]
fn missing_everywhere_is_same() {
	let merged = merge(&empty(), &empty(), &empty());

	assert_eq!(merged, Merged::default());
}

#[test]
fn null_in_anki_and_missing_elsewhere_is_same() {
	let merged = merge(&empty(), &empty(), &one(Value::Null));

	assert_eq!(merged, Merged::default());
}

#[test]
fn repo_key_missing_from_anki_and_base_goes_to_anki() {
	let merged = merge(&one(int(30)), &empty(), &empty());

	assert_eq!(merged.to_anki, one(int(30)));
	assert_eq!(merged.base, one(int(30)));
}

#[test]
fn base_only_key_gone_from_both_sides_drops_it_from_base() {
	let merged = merge(&empty(), &one(int(20)), &empty());

	assert_eq!(merged.base, empty());
	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.to_repo, empty());
}

#[test]
fn first_run_takes_anki() {
	let anki = SettingMap::from([
		(
			"collection/scheduling".to_owned(),
			[("fsrs".to_owned(), Value::Bool(false))].into(),
		),
		(
			PATH.to_owned(),
			[
				(KEY.to_owned(), int(20)),
				("this_deck_new_per_day".to_owned(), Value::Null),
			]
			.into(),
		),
	]);
	let expected = SettingMap::from([
		(
			"collection/scheduling".to_owned(),
			[("fsrs".to_owned(), Value::Bool(false))].into(),
		),
		(PATH.to_owned(), [(KEY.to_owned(), int(20))].into()),
	]);

	let merged = first_run(&anki);

	assert_eq!(merged.to_anki, empty());
	assert_eq!(merged.conflict, []);
	assert_eq!(merged.to_repo, expected);
	assert_eq!(merged.base, expected);
}

#[test]
fn first_run_drops_section_of_only_nulls() {
	let anki = SettingMap::from([(PATH.to_owned(), [(KEY.to_owned(), Value::Null)].into())]);

	assert_eq!(first_run(&anki), Merged::default());
}
