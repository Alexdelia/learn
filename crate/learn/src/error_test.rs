use std::io;

use crate::error::Error;

#[test]
fn debug_renders_display_message() {
	let error = Error::Command("bad".to_owned());

	assert_eq!(format!("{error:?}"), "bad");
	assert_eq!(error.to_string(), "bad");
}

#[test]
fn io_error_converts() {
	let error = Error::from(io::Error::other("closed"));

	assert_eq!(error.to_string(), "closed");
}

#[test]
fn rank_error_converts() {
	let error = Error::from(rank::Error::Parse("bad".to_owned()));

	assert_eq!(error.to_string(), "rank.tsv: bad");
}

#[test]
fn subject_error_converts() {
	let error = Error::from(subject::Error::Item {
		id: "france".to_owned(),
		message: "bad".to_owned(),
	});

	assert_eq!(error.to_string(), "france: bad");
}

#[test]
fn picture_error_converts() {
	let error = Error::from(picture::Error::NotFound("X.jpg".to_owned()));

	assert_eq!(error.to_string(), "X.jpg: not on Commons");
}

#[test]
fn sync_error_converts() {
	let error = Error::from(sync::Error::Git("boom".to_owned()));

	assert_eq!(error.to_string(), "git: boom");
}

#[test]
fn anki_error_converts() {
	let error = Error::from(anki::Error::Anki("refused".to_owned()));

	assert_eq!(error.to_string(), "Anki: refused");
}

#[test]
fn prompt_error_names_login() {
	let error = Error::LoginPrompt("eof".to_owned());

	assert_eq!(error.to_string(), "AnkiWeb login prompt: eof");
}

#[test]
fn source_error_converts() {
	let error = Error::from(geography_source::Error::Pew("no Year column".to_owned()));

	assert_eq!(error.to_string(), "Pew CSV: no Year column");
}

#[test]
fn store_error_converts() {
	let error = Error::from(store::Error::NoItem("iron".to_owned()));

	assert_eq!(error.to_string(), "iron: no such item");
}

#[test]
fn item_error_converts() {
	let store = Error::from(item::Error::Store(store::Error::NoItem("iron".to_owned())));
	let parse = Error::from(item::Error::Parse {
		message: "m".to_owned(),
		what: "w".to_owned(),
	});

	assert_eq!(store.to_string(), "iron: no such item");
	assert_eq!(parse.to_string(), "w: m");
}
