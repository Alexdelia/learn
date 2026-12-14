use anki::{Collection as _, MovedBack, SettingMap};

use crate::collection::FakeCollection;

fn setting_map(text: &str) -> SettingMap {
	serde_json::from_str(text).unwrap()
}

#[test]
fn settings_of_empty_fake_is_empty() {
	let fake = FakeCollection::new();
	assert_eq!(
		fake.settings(&["learn::chemistry"]).unwrap().setting,
		SettingMap::new()
	);
}

#[test]
fn settings_returns_seeded_collection_and_listed_deck() {
	let fake = FakeCollection::new();
	fake.seed_settings(setting_map(
		r#"{"collection/review": {"learn_ahead_secs": 1200},
			"deck/chemistry/daily_limit": {"new_per_day": 20},
			"deck/physics/daily_limit": {"new_per_day": 5}}"#,
	));

	assert_eq!(
		fake.settings(&["learn::chemistry"]).unwrap().setting,
		setting_map(
			r#"{"collection/review": {"learn_ahead_secs": 1200},
				"deck/chemistry/daily_limit": {"new_per_day": 20}}"#
		)
	);
}

#[test]
fn settings_maps_nested_deck_to_folder() {
	let fake = FakeCollection::new();
	fake.seed_settings(setting_map(
		r#"{"deck/chemistry/organic/lapse": {"leech_threshold": 8}}"#,
	));

	assert_eq!(
		fake.settings(&["learn::chemistry::organic"])
			.unwrap()
			.setting,
		setting_map(r#"{"deck/chemistry/organic/lapse": {"leech_threshold": 8}}"#)
	);
	assert_eq!(
		fake.settings(&["learn::chemistry"]).unwrap().setting,
		SettingMap::new()
	);
}

#[test]
fn set_settings_round_trip() {
	let fake = FakeCollection::new();
	let wanted = setting_map(
		r#"{"collection/review": {"learn_ahead_secs": 600},
			"deck/chemistry/daily_limit": {"new_per_day": 25}}"#,
	);

	fake.set_settings(&["learn::chemistry"], &wanted).unwrap();

	assert_eq!(
		fake.settings(&["learn::chemistry"]).unwrap().setting,
		wanted
	);
}

#[test]
fn set_settings_merges_per_key() {
	let fake = FakeCollection::new();
	fake.seed_settings(setting_map(
		r#"{"deck/chemistry/daily_limit": {"new_per_day": 20, "review_per_day": 200}}"#,
	));

	fake.set_settings(
		&["learn::chemistry"],
		&setting_map(r#"{"deck/chemistry/daily_limit": {"new_per_day": 25}}"#),
	)
	.unwrap();

	assert_eq!(
		fake.settings(&["learn::chemistry"]).unwrap().setting,
		setting_map(
			r#"{"deck/chemistry/daily_limit": {"new_per_day": 25, "review_per_day": 200}}"#
		)
	);
}

#[test]
fn set_settings_null_clears_key() {
	let fake = FakeCollection::new();
	fake.seed_settings(setting_map(
		r#"{"deck/chemistry/daily_limit": {"new_per_day": 20, "review_limit": 5}}"#,
	));

	fake.set_settings(
		&["learn::chemistry"],
		&setting_map(r#"{"deck/chemistry/daily_limit": {"review_limit": null}}"#),
	)
	.unwrap();

	assert_eq!(
		fake.settings(&["learn::chemistry"]).unwrap().setting,
		setting_map(r#"{"deck/chemistry/daily_limit": {"new_per_day": 20}}"#)
	);
}

#[test]
fn set_settings_forced_failure_writes_nothing() {
	let fake = FakeCollection::new();
	fake.fail_call("set_settings", 0);

	let result = fake.set_settings(
		&["learn::chemistry"],
		&setting_map(r#"{"collection/review": {"learn_ahead_secs": 600}}"#),
	);

	assert!(result.is_err());
	assert_eq!(fake.settings(&[]).unwrap().setting, SettingMap::new());
}

#[test]
fn set_settings_refuses_deck_outside_list_and_writes_nothing() {
	let fake = FakeCollection::new();

	let result = fake.set_settings(
		&["learn::chemistry"],
		&setting_map(
			r#"{"collection/review": {"learn_ahead_secs": 600},
				"deck/physics/daily_limit": {"new_per_day": 25}}"#,
		),
	);

	assert!(result.is_err());
	assert_eq!(
		fake.settings(&["learn::chemistry", "learn::physics"])
			.unwrap()
			.setting,
		SettingMap::new()
	);
}

#[test]
fn settings_parent_deck_uses_learn_folder() {
	let fake = FakeCollection::new();
	fake.seed_settings(setting_map(
		r#"{"collection/review": {"learn_ahead_secs": 1200},
			"deck/learn/daily_limit": {"new_per_day": 20},
			"deck/chemistry/daily_limit": {"new_per_day": 5}}"#,
	));

	assert_eq!(
		fake.settings(&["learn"]).unwrap().setting,
		setting_map(
			r#"{"collection/review": {"learn_ahead_secs": 1200},
				"deck/learn/daily_limit": {"new_per_day": 20}}"#
		)
	);
	assert_eq!(
		fake.settings(&["learn", "learn::chemistry"])
			.unwrap()
			.setting,
		setting_map(
			r#"{"collection/review": {"learn_ahead_secs": 1200},
				"deck/learn/daily_limit": {"new_per_day": 20},
				"deck/chemistry/daily_limit": {"new_per_day": 5}}"#
		)
	);
}

#[test]
fn set_settings_parent_deck_round_trips() {
	let fake = FakeCollection::new();
	let wanted = setting_map(r#"{"deck/learn/daily_limit": {"new_per_day": 55}}"#);

	fake.set_settings(&["learn"], &wanted).unwrap();

	assert_eq!(fake.settings(&["learn"]).unwrap().setting, wanted);
}

#[test]
fn settings_report_listed_deck_moved_back_once() {
	let fake = FakeCollection::new();
	fake.move_off_own_preset("learn::chemistry", "Default");
	fake.move_off_own_preset("learn::physics", "Shared");

	let first = fake.settings(&["learn::chemistry"]).unwrap().moved_back;
	let second = fake.settings(&["learn::chemistry"]).unwrap().moved_back;

	assert_eq!(
		first,
		[MovedBack {
			deck: "learn::chemistry".to_owned(),
			preset: "Default".to_owned(),
		}]
	);
	assert_eq!(second, []);
	assert_eq!(
		fake.settings(&["learn::physics"]).unwrap().moved_back.len(),
		1
	);
}
