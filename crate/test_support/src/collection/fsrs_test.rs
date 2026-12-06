use anki::{Collection as _, Error, FsrsFit, SettingMap};
use serde_json::json;

use crate::collection::FakeCollection;

const DECK: &str = "learn::chemistry";
const FIT: [f64; 2] = [0.5, 1.5];

fn weight_of(fake: &FakeCollection) -> Option<serde_json::Value> {
	fake.settings(&[DECK])
		.unwrap()
		.setting
		.get("deck/chemistry/fsrs")
		.and_then(|section| section.get("weight"))
		.cloned()
}

#[test]
fn optimize_without_seeded_fit_declines() {
	let fake = FakeCollection::new();

	assert_eq!(fake.optimize_fsrs(DECK).unwrap(), FsrsFit::Declined);
	assert_eq!(fake.optimize_count(), 1);
	assert_eq!(weight_of(&fake), None);
}

#[test]
fn optimize_writes_seeded_fit_to_deck_setting() {
	let fake = FakeCollection::new();
	fake.seed_fsrs_fit(FIT.to_vec());

	assert_eq!(
		fake.optimize_fsrs(DECK).unwrap(),
		FsrsFit::Changed(FIT.to_vec())
	);
	assert_eq!(weight_of(&fake), Some(json!(FIT)));
}

#[test]
fn optimize_with_fit_equal_to_current_weight_is_unchanged() {
	let fake = FakeCollection::new();
	fake.seed_settings(SettingMap::from([(
		"deck/chemistry/fsrs".to_owned(),
		[("weight".to_owned(), json!(FIT))].into(),
	)]));
	fake.seed_fsrs_fit(FIT.to_vec());

	assert_eq!(fake.optimize_fsrs(DECK).unwrap(), FsrsFit::Unchanged);
}

#[test]
fn optimize_fails_when_forced() {
	let fake = FakeCollection::new();
	fake.fail_call("optimize_fsrs", 0);

	assert!(matches!(fake.optimize_fsrs(DECK), Err(Error::Anki(_))));
}
