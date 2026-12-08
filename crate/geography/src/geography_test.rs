extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use store::Store;
use subject::{CardOrder, Subject as _, SubjectName};

use crate::geography::Geography;

#[test]
fn name_is_geography() {
	assert_eq!(
		Geography.name(),
		SubjectName {
			deck: "learn::geography",
			dir: "geography",
			model: "learn-geography",
		}
	);
}

#[test]
fn card_list_is_the_four_cards() {
	assert_eq!(
		Geography.card_list(),
		["flag_name", "map_name", "capital", "population"]
	);
}

#[test]
fn text_field_list_is_hook_and_captions() {
	assert_eq!(
		Geography.text_field_list(),
		[
			"hook",
			"caption_1",
			"caption_2",
			"caption_3",
			"caption_4",
			"caption_5",
			"caption_6"
		]
	);
}

#[test]
fn pull_goes_through_the_trait() {
	let note = NoteInfo {
		card_list: Vec::new(),
		field: BTreeMap::from([("hook".to_owned(), "New".to_owned())]),
		model_name: "learn-geography".to_owned(),
		modified: 1,
		note_id: 1,
		tag_list: Vec::new(),
	};
	let text =
		"hook = \"Old\"\nid = \"france\"\nkind = \"country\"\n\n[name]\nofficial = \"France\"\n";

	assert_eq!(
		Geography.pull(text, &note).unwrap(),
		text.replace("Old", "New")
	);
}

#[test]
fn load_goes_through_the_trait() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(Geography.load(&store).unwrap(), []);
}

#[test]
fn order_is_per_card_and_empty_for_now() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(
		Geography.order(&store, &[]).unwrap(),
		CardOrder::ByCard(BTreeMap::new())
	);
}
