use serde_json::{Value, json};

use toml_edit::DocumentMut;

use crate::error::Error;
use crate::marker::{has_marker, placeholder, repo_line, wrap_conflict};
use crate::section::Conflict;
use crate::test_support::int;

fn conflict(repo: Value, anki: Value) -> Conflict {
	Conflict {
		anki,
		key: "new_per_day".to_owned(),
		path: "deck/chemistry/daily_limit".to_owned(),
		repo,
	}
}

fn text_with_placeholder() -> String {
	format!(
		"review_per_day = 200\nnew_per_day = \"{}\"\nother = 1\n",
		placeholder("new_per_day")
	)
}

#[test]
fn markers_written_around_key() {
	let text = wrap_conflict(
		&text_with_placeholder(),
		&conflict(int(30), int(25)),
		"new_per_day = 30\n",
	)
	.unwrap();

	assert_eq!(
		text,
		"review_per_day = 200\n\
		<<<<<<< repo\n\
		new_per_day = 30\n\
		=======\n\
		new_per_day = 25\n\
		>>>>>>> anki\n\
		other = 1\n"
	);
}

#[test]
fn anki_unset_leaves_its_side_empty() {
	let text = wrap_conflict(
		&text_with_placeholder(),
		&conflict(int(30), json!(null)),
		"new_per_day = 30\n",
	)
	.unwrap();

	assert_eq!(
		text,
		"review_per_day = 200\n\
		<<<<<<< repo\n\
		new_per_day = 30\n\
		=======\n\
		>>>>>>> anki\n\
		other = 1\n"
	);
}

#[test]
fn text_without_placeholder_is_unchanged() {
	let text = "other = 1\n";

	assert_eq!(
		wrap_conflict(text, &conflict(int(30), int(25)), "new_per_day = 30\n").unwrap(),
		text
	);
}

#[test]
fn marker_found_on_its_own_line() {
	assert!(has_marker("a = 1\n<<<<<<< repo\nb = 2\n"));
}

#[test]
fn plain_file_has_no_marker() {
	assert!(!has_marker("a = \"<<<<<<< repo\"\n"));
}

#[test]
fn separator_alone_is_not_a_marker() {
	assert!(!has_marker("a = 1\n=======\n"));
}

#[test]
fn anki_side_with_null_inside_is_error() {
	let result = wrap_conflict(
		&text_with_placeholder(),
		&conflict(int(30), json!([null])),
		"new_per_day = 30\n",
	);

	assert_eq!(result, Err(Error::NullInside("new_per_day".to_owned())));
}

#[test]
fn repo_line_keeps_trailing_comment_and_spacing() {
	let document: DocumentMut = "# why\nnew_per_day   =   30 # keep\nother = 1\n"
		.parse()
		.unwrap();

	assert_eq!(
		repo_line(&document, "new_per_day"),
		"new_per_day   =   30 # keep\n"
	);
}

#[test]
fn repo_line_keeps_multi_line_array_layout() {
	let document: DocumentMut = "new_per_day = [\n\t1,\n\t2,\n]\n".parse().unwrap();

	assert_eq!(
		repo_line(&document, "new_per_day"),
		"new_per_day = [\n\t1,\n\t2,\n]\n"
	);
}

#[test]
fn repo_line_of_missing_key_is_empty() {
	let document: DocumentMut = "other = 1\n".parse().unwrap();

	assert_eq!(repo_line(&document, "new_per_day"), "");
}

#[test]
fn conflict_text_keeps_original_repo_line_in_markers() {
	let text = wrap_conflict(
		&text_with_placeholder(),
		&conflict(int(30), int(25)),
		"new_per_day   =   30 # keep\n",
	)
	.unwrap();

	assert!(text.contains("<<<<<<< repo\nnew_per_day   =   30 # keep\n=======\n"));
}
