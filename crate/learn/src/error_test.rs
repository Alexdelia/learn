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
fn store_error_converts() {
	let error = Error::from(store::Error::NoItem("iron".to_owned()));

	assert_eq!(error.to_string(), "iron: no such item");
}
