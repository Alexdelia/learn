use serde_json::{Value, json};
use setting::SettingMap;
use subject::Subject as _;
use test_support::FakeSubject;

use crate::error::Error;
use crate::parent_limit::ensure_parent_limits;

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

fn alpha_beta() -> [subject::SubjectName; 2] {
	[FakeSubject::alpha().name(), FakeSubject::beta().name()]
}

fn limits(new_values: [i32; 3], review_values: [i32; 3]) -> SettingMap {
	setting([
		(
			"deck/learn/daily_limit",
			"new_per_day",
			json!(new_values[0]),
		),
		(
			"deck/learn/daily_limit",
			"review_per_day",
			json!(review_values[0]),
		),
		(
			"deck/alpha/daily_limit",
			"new_per_day",
			json!(new_values[1]),
		),
		(
			"deck/alpha/daily_limit",
			"review_per_day",
			json!(review_values[1]),
		),
		("deck/beta/daily_limit", "new_per_day", json!(new_values[2])),
		(
			"deck/beta/daily_limit",
			"review_per_day",
			json!(review_values[2]),
		),
	])
}

#[test]
fn parent_equal_to_sum_passes_for_new_and_review() {
	let map = limits([50_i32, 20_i32, 30_i32], [500_i32, 200_i32, 300_i32]);

	assert_eq!(ensure_parent_limits(&map, &alpha_beta()), Ok(()));
}

#[test]
fn new_per_day_error_comes_before_review() {
	let map = limits([20_i32, 20_i32, 30_i32], [200_i32, 200_i32, 300_i32]);

	assert_eq!(
		ensure_parent_limits(&map, &alpha_beta()),
		Err(Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 20,
			subject_list: vec![
				("learn::alpha".to_owned(), 20),
				("learn::beta".to_owned(), 30),
			],
			minimum: 50,
		})
	);
}

#[test]
fn review_per_day_error_when_new_passes() {
	let mut map = limits([50_i32, 20_i32, 30_i32], [500_i32, 200_i32, 300_i32]);
	drop(
		map.get_mut("deck/learn/daily_limit")
			.unwrap()
			.insert("review_per_day".to_owned(), json!(499_i32)),
	);

	assert_eq!(
		ensure_parent_limits(&map, &alpha_beta()),
		Err(Error::ParentLimit {
			key: "review_per_day".to_owned(),
			value: 499,
			subject_list: vec![
				("learn::alpha".to_owned(), 200),
				("learn::beta".to_owned(), 300),
			],
			minimum: 500,
		})
	);
}

#[test]
fn this_deck_override_replaces_preset_and_names_itself() {
	let mut map = limits([100_i32, 20_i32, 30_i32], [500_i32, 200_i32, 300_i32]);
	let parent = map.get_mut("deck/learn/daily_limit").unwrap();
	drop(parent.insert("this_deck_new_per_day".to_owned(), json!(40_i32)));
	let beta = map.get_mut("deck/beta/daily_limit").unwrap();
	drop(beta.insert("this_deck_new_per_day".to_owned(), json!(35_i32)));

	assert_eq!(
		ensure_parent_limits(&map, &alpha_beta()),
		Err(Error::ParentLimit {
			key: "this_deck_new_per_day".to_owned(),
			value: 40,
			subject_list: vec![
				("learn::alpha".to_owned(), 20),
				("learn::beta".to_owned(), 35),
			],
			minimum: 55,
		})
	);
}

#[test]
fn null_override_falls_back_to_preset() {
	let mut map = limits([50_i32, 20_i32, 30_i32], [500_i32, 200_i32, 300_i32]);
	let parent = map.get_mut("deck/learn/daily_limit").unwrap();
	drop(parent.insert("this_deck_new_per_day".to_owned(), Value::Null));
	let beta = map.get_mut("deck/beta/daily_limit").unwrap();
	drop(beta.insert("this_deck_new_per_day".to_owned(), Value::Null));

	assert_eq!(ensure_parent_limits(&map, &alpha_beta()), Ok(()));
}

#[test]
fn missing_or_null_preset_limit_counts_zero() {
	let mut missing_parent = limits([50_i32, 20_i32, 30_i32], [500_i32, 200_i32, 300_i32]);
	let missing_parent_limit = missing_parent.get_mut("deck/learn/daily_limit").unwrap();
	drop(missing_parent_limit.remove("new_per_day"));
	assert_eq!(
		ensure_parent_limits(&missing_parent, &alpha_beta()),
		Err(Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 0,
			subject_list: vec![
				("learn::alpha".to_owned(), 20),
				("learn::beta".to_owned(), 30),
			],
			minimum: 50,
		})
	);

	let mut null_parent = limits([50_i32, 20_i32, 30_i32], [500_i32, 200_i32, 300_i32]);
	let null_parent_limit = null_parent.get_mut("deck/learn/daily_limit").unwrap();
	drop(null_parent_limit.insert("new_per_day".to_owned(), Value::Null));
	assert_eq!(
		ensure_parent_limits(&null_parent, &alpha_beta()),
		Err(Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 0,
			subject_list: vec![
				("learn::alpha".to_owned(), 20),
				("learn::beta".to_owned(), 30),
			],
			minimum: 50,
		})
	);

	let mut missing_subject = limits([50_i32, 20_i32, 30_i32], [500_i32, 200_i32, 300_i32]);
	let alpha = missing_subject.get_mut("deck/alpha/daily_limit").unwrap();
	drop(alpha.remove("new_per_day"));
	let beta = missing_subject.get_mut("deck/beta/daily_limit").unwrap();
	drop(beta.insert("new_per_day".to_owned(), Value::Null));
	assert_eq!(
		ensure_parent_limits(&missing_subject, &alpha_beta()),
		Ok(())
	);
}

#[test]
fn non_integer_limit_counts_zero() {
	let mut map = limits([50_i32, 20_i32, 30_i32], [500_i32, 200_i32, 300_i32]);
	let parent = map.get_mut("deck/learn/daily_limit").unwrap();
	drop(parent.insert("new_per_day".to_owned(), json!("many")));

	assert_eq!(
		ensure_parent_limits(&map, &alpha_beta()),
		Err(Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 0,
			subject_list: vec![
				("learn::alpha".to_owned(), 20),
				("learn::beta".to_owned(), 30),
			],
			minimum: 50,
		})
	);
}

#[test]
fn error_lists_subjects_in_name_order() {
	let map = limits([20_i32, 20_i32, 30_i32], [200_i32, 200_i32, 300_i32]);
	let reversed = [FakeSubject::beta().name(), FakeSubject::alpha().name()];

	assert_eq!(
		ensure_parent_limits(&map, &reversed),
		Err(Error::ParentLimit {
			key: "new_per_day".to_owned(),
			value: 20,
			subject_list: vec![
				("learn::beta".to_owned(), 30),
				("learn::alpha".to_owned(), 20),
			],
			minimum: 50,
		})
	);
}
