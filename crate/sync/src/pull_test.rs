extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;

use crate::error::Error;
use crate::pull::pull;

const ITEM: &str = "hook = \"Strong\"\nid = \"iron\"\nkind = \"element\"\nname = \"Iron\"\nuses = \"tools\"\n\n[[picture]]\ncaption = \"Rust\"\nfile = \"picture-2.jpg\"\nkind = \"nature\"\nslot = 2\n";

fn note(pair_list: &[(&str, &str)]) -> NoteInfo {
	NoteInfo {
		card_list: Vec::new(),
		field: pair_list
			.iter()
			.map(|pair| (pair.0.to_owned(), pair.1.to_owned()))
			.collect::<BTreeMap<_, _>>(),
		model_name: "learn-chemistry".to_owned(),
		modified: 1,
		note_id: 1,
		tag_list: Vec::new(),
	}
}

#[test]
fn writes_changed_text_only() {
	let pulled = pull(
		ITEM,
		&note(&[
			("name", "Iron"),
			("hook", "<div>Hard</div>"),
			("caption_2", "Rust"),
		]),
	)
	.unwrap();

	assert_eq!(pulled, ITEM.replace("Strong", "Hard"));
}

#[test]
fn unchanged_text_leaves_item_untouched() {
	let pulled = pull(ITEM, &note(&[("name", "Iron"), ("uses", "tools")])).unwrap();

	assert_eq!(pulled, ITEM);
}

#[test]
fn empty_anki_field_removes_key() {
	let pulled = pull(ITEM, &note(&[("uses", "")])).unwrap();

	assert_eq!(pulled, ITEM.replace("uses = \"tools\"\n", ""));
}

#[test]
fn repo_owned_field_ignored() {
	let pulled = pull(ITEM, &note(&[("symbol", "Xx"), ("kind", "alloy")])).unwrap();

	assert_eq!(pulled, ITEM);
}

#[test]
fn trailing_newline_trimmed() {
	let pulled = pull(
		ITEM,
		&note(&[("hook", "Hard<br>"), ("uses", "tools<div></div>")]),
	)
	.unwrap();

	assert_eq!(pulled, ITEM.replace("Strong", "Hard"));
}

#[test]
fn missing_note_field_is_left() {
	assert_eq!(pull(ITEM, &note(&[])).unwrap(), ITEM);
}

#[test]
fn invalid_item_text_fails() {
	assert!(matches!(
		pull("hook = [", &note(&[("hook", "x")])),
		Err(Error::Parse { file, message }) if file == "item" && !message.is_empty()
	));
}

#[test]
fn empty_required_field_keeps_repo_value() {
	let pulled = pull(
		ITEM,
		&note(&[("name", ""), ("hook", "<br>"), ("caption_2", "")]),
	)
	.unwrap();

	assert_eq!(pulled, ITEM);
}

#[test]
fn pulls_caption_of_slot() {
	let pulled = pull(ITEM, &note(&[("caption_2", "Red <b>rust</b>")])).unwrap();

	assert_eq!(pulled, ITEM.replace("\"Rust\"", "\"Red rust\""));
}

#[test]
fn emptied_caption_keeps_repo_value() {
	let pulled = pull(ITEM, &note(&[("caption_2", "<div></div>")])).unwrap();

	assert_eq!(pulled, ITEM);
}

#[test]
fn caption_of_removed_slot_is_not_pulled() {
	let pulled = pull(
		ITEM,
		&note(&[("caption_1", "Old subject"), ("caption_6", "Other")]),
	)
	.unwrap();

	assert_eq!(pulled, ITEM);
	assert!(!pulled.contains("slot = 1"));
}
