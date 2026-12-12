extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;

use crate::decision::{Decision, decide as decide_with};
use crate::state::Seen;

fn decide<'note>(
	repo: &BTreeMap<String, String>,
	note: Option<&'note NoteInfo>,
	seen: Option<&Seen>,
	item_tag_list: &[String],
) -> Decision<'note> {
	let text_field_list = ["name".to_owned(), "uses".to_owned()];
	decide_with(repo, note, seen, item_tag_list, &text_field_list)
}

fn map(pair_list: &[(&str, &str)]) -> BTreeMap<String, String> {
	pair_list
		.iter()
		.map(|pair| (pair.0.to_owned(), pair.1.to_owned()))
		.collect()
}

fn note(modified: i64, pair_list: &[(&str, &str)]) -> NoteInfo {
	NoteInfo {
		card_list: Vec::new(),
		field: map(pair_list),
		model_name: "learn-chemistry".to_owned(),
		modified,
		note_id: 1,
		tag_list: Vec::new(),
	}
}

fn seen(modified: i64) -> Seen {
	Seen {
		flag: BTreeMap::new(),
		mastered: false,
		modified,
	}
}

#[test]
fn no_note_creates() {
	assert_eq!(
		decide(&map(&[("name", "Iron")]), None, None, &[]),
		Decision::Create
	);
}

#[test]
fn no_note_with_record_deletes() {
	assert_eq!(
		decide(&map(&[("name", "Iron")]), None, Some(&seen(5)), &[]),
		Decision::Delete
	);
}

#[test]
fn note_without_record_is_pulled() {
	let repo = map(&[("name", "Iron")]);
	let found = note(5, &[("name", "Iron")]);

	assert_eq!(
		decide(&repo, Some(&found), None, &[]),
		Decision::Pull(&found)
	);
}

#[test]
fn modified_note_is_pulled() {
	let repo = map(&[("name", "Iron")]);
	let found = note(6, &[("name", "Iron")]);

	assert_eq!(
		decide(&repo, Some(&found), Some(&seen(5)), &[]),
		Decision::Pull(&found)
	);
}

#[test]
fn unchanged_note_differing_repo_is_pushed() {
	let repo = map(&[("name", "Iron")]);
	let found = note(5, &[("name", "Fer")]);

	assert_eq!(
		decide(&repo, Some(&found), Some(&seen(5)), &[]),
		Decision::Push(&found)
	);
}

#[test]
fn unchanged_and_equal_is_same() {
	let repo = map(&[("name", "Iron")]);
	let found = note(5, &[("name", "Iron")]);

	assert_eq!(
		decide(&repo, Some(&found), Some(&seen(5)), &[]),
		Decision::Same(&found)
	);
}

#[test]
fn both_changed_pulls() {
	let repo = map(&[("name", "Iron")]);
	let found = note(6, &[("name", "Fer")]);

	assert_eq!(
		decide(&repo, Some(&found), Some(&seen(5)), &[]),
		Decision::Pull(&found)
	);
}

#[test]
fn phone_div_html_equals_repo_text() {
	let repo = map(&[("uses", "a<br>b")]);
	let phone = note(5, &[("uses", "<div>a</div><div>b</div>")]);

	assert_eq!(
		decide(&repo, Some(&phone), Some(&seen(5)), &[]),
		Decision::Same(&phone)
	);
}

#[test]
fn trailing_newline_is_ignored() {
	let repo = map(&[("uses", "a")]);
	let phone = note(5, &[("uses", "a<br>")]);

	assert_eq!(
		decide(&repo, Some(&phone), Some(&seen(5)), &[]),
		Decision::Same(&phone)
	);
}

#[test]
fn repo_owned_difference_is_pushed() {
	let repo = map(&[("symbol", "Fe")]);
	let phone = note(5, &[("symbol", "Xx")]);

	assert_eq!(
		decide(&repo, Some(&phone), Some(&seen(5)), &[]),
		Decision::Push(&phone)
	);
}

#[test]
fn missing_note_field_counts_as_empty() {
	let repo = map(&[("uses", "tools")]);
	let found = note(5, &[]);

	assert_eq!(
		decide(&repo, Some(&found), Some(&seen(5)), &[]),
		Decision::Push(&found)
	);
}

#[test]
fn missing_item_tag_is_pushed() {
	let repo = map(&[("name", "Iron")]);
	let mut tagged = note(5, &[("name", "Iron")]);
	tagged.tag_list = vec!["metal".to_owned()];
	let want = ["metal".to_owned(), "hard".to_owned()];

	assert_eq!(
		decide(&repo, Some(&tagged), Some(&seen(5)), &want),
		Decision::Push(&tagged)
	);
	assert_eq!(
		decide(&repo, Some(&tagged), Some(&seen(5)), &want[..1]),
		Decision::Same(&tagged)
	);
}

#[test]
fn tag_differing_only_in_case_is_same() {
	let repo = map(&[("name", "Iron")]);
	let mut tagged = note(5, &[("name", "Iron")]);
	tagged.tag_list = vec!["Ytterby".to_owned(), "\u{c9}cole".to_owned()];
	let want = ["ytterby".to_owned(), "\u{e9}cole".to_owned()];

	assert_eq!(
		decide(&repo, Some(&tagged), Some(&seen(5)), &want),
		Decision::Same(&tagged)
	);
}
