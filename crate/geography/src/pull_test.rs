extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use subject::Error;

use crate::pull::pull;

const ITEM: &str = "id = \"france\"\nkind = \"country\"\n\n[name]\nofficial = \"France\"\n\n[population]\nvalue = 68000000\nyear = 2024\nsource = \"https://s\"\n\n[[picture]]\nslot = 1\nkind = \"flag\"\nfile = \"picture-1.svg\"\ncaption = \"Flag\"\n\n[[picture]]\nslot = 3\nkind = \"landmark\"\nfile = \"picture-3.jpg\"\ncaption = \"Tram\"\ndescription = \"Old tram.\"\n";

fn note(pair_list: &[(&str, &str)]) -> NoteInfo {
	NoteInfo {
		card_list: Vec::new(),
		field: pair_list
			.iter()
			.map(|pair| (pair.0.to_owned(), pair.1.to_owned()))
			.collect::<BTreeMap<_, _>>(),
		model_name: "learn-geography".to_owned(),
		modified: 1,
		note_id: 1,
		tag_list: Vec::new(),
	}
}

#[test]
fn population_is_not_pulled() {
	let pulled = pull(
		ITEM,
		&note(&[("population_label", "999 (2030)"), ("population", "1")]),
	)
	.unwrap();

	assert_eq!(pulled, ITEM);
}

#[test]
fn hook_not_pulled() {
	assert_eq!(
		pull(ITEM, &note(&[("hook", "<div>New</div>")])).unwrap(),
		ITEM
	);
}

#[test]
fn description_pulled_back() {
	let pulled = pull(
		ITEM,
		&note(&[
			("description_3", "Yellow <b>tram</b>"),
			("description_5", "Ghost"),
		]),
	)
	.unwrap();

	assert_eq!(pulled, ITEM.replace("Old tram.", "Yellow tram"));
}

#[test]
fn emptied_description_keeps_repo_value() {
	assert_eq!(pull(ITEM, &note(&[("description_3", "")])).unwrap(), ITEM);
}

#[test]
fn pulls_caption_of_existing_slot_only() {
	let pulled = pull(
		ITEM,
		&note(&[("caption_3", "Blue <b>tram</b>"), ("caption_4", "Ghost")]),
	)
	.unwrap();

	assert_eq!(pulled, ITEM.replace("\"Tram\"", "\"Blue tram\""));
}

#[test]
fn unchanged_text_leaves_item_untouched() {
	assert_eq!(
		pull(
			ITEM,
			&note(&[("caption_3", "Tram"), ("description_3", "Old tram.")])
		)
		.unwrap(),
		ITEM
	);
}

#[test]
fn emptied_caption_keeps_repo_value() {
	assert_eq!(pull(ITEM, &note(&[("caption_3", "")])).unwrap(), ITEM);
}

#[test]
fn missing_note_field_is_left() {
	assert_eq!(pull(ITEM, &note(&[])).unwrap(), ITEM);
}

#[test]
fn invalid_item_text_fails() {
	assert!(matches!(
		pull("hook = [", &note(&[("caption_1", "x")])),
		Err(Error::Parse { file, message }) if file == "item" && !message.is_empty()
	));
}

#[test]
fn inline_picture_array_cannot_be_written() {
	let text = "id = \"france\"\nkind = \"country\"\npicture = [{ slot = 3, kind = \"landmark\", file = \"picture-3.jpg\", caption = \"Flag\", source = \"s\", author = \"a\", license = \"l\" }]\n\n[name]\nofficial = \"France\"\n";

	assert!(matches!(
		pull(text, &note(&[("caption_3", "Other")])),
		Err(Error::Parse { file, message }) if file == "picture" && !message.is_empty()
	));
}

#[test]
fn flag_caption_not_pulled() {
	assert_eq!(
		pull(
			ITEM,
			&note(&[("caption_1", "Stale"), ("description_1", "Stale")])
		)
		.unwrap(),
		ITEM
	);
}
