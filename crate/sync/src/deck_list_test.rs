use subject::Subject as _;
use test_support::FakeSubject;

use crate::deck_list::deck_list;

#[test]
fn deck_list_starts_with_parent_deck() {
	let name_list = [FakeSubject::alpha().name(), FakeSubject::beta().name()];

	assert_eq!(
		deck_list(&name_list),
		vec!["learn", "learn::alpha", "learn::beta"]
	);
}

#[test]
fn deck_list_with_no_subject_has_parent_deck() {
	assert_eq!(deck_list(&[]), vec!["learn"]);
}
