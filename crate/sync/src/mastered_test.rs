use jiff::civil::date;

use crate::mastered::{Mastered, reconcile};

#[test]
fn repo_date_and_tag_nothing() {
	assert_eq!(
		reconcile(Some(date(2026, 11, 28)), true, true),
		Mastered::Nothing
	);
	assert_eq!(
		reconcile(Some(date(2026, 11, 28)), true, false),
		Mastered::Nothing
	);
}

#[test]
fn repo_date_without_tag_adds_tag() {
	assert_eq!(
		reconcile(Some(date(2026, 11, 28)), false, false),
		Mastered::AddTag
	);
	assert_eq!(
		reconcile(Some(date(2026, 11, 28)), false, true),
		Mastered::AddTag
	);
}

#[test]
fn tag_after_repo_delete_removes_tag() {
	assert_eq!(reconcile(None, true, true), Mastered::RemoveTag);
}

#[test]
fn new_phone_tag_writes_date() {
	assert_eq!(reconcile(None, true, false), Mastered::WriteDate);
}

#[test]
fn neither_nothing() {
	assert_eq!(reconcile(None, false, false), Mastered::Nothing);
	assert_eq!(reconcile(None, false, true), Mastered::Nothing);
}
