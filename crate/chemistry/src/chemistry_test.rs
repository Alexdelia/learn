extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anki::NoteInfo;
use store::Store;
use subject::{CardOrder, ItemView, Subject as _, SubjectName};

use crate::chemistry::Chemistry;

#[test]
fn name_is_chemistry() {
	assert_eq!(
		Chemistry.name(),
		SubjectName {
			deck: "learn::chemistry",
			dir: "chemistry",
			model: "learn-chemistry",
		}
	);
}

#[test]
fn id_separator_is_dash() {
	assert_eq!(Chemistry.id_separator(), '-');
}

#[test]
fn card_list_is_the_eleven_cards() {
	let card_list = Chemistry.card_list();

	assert_eq!(card_list.len(), 11);
	assert_eq!(card_list.first(), Some(&"fact"));
	assert_eq!(card_list.last(), Some(&"number"));
}

#[test]
fn text_field_list_is_every_note_text_field() {
	let text_field_list = Chemistry.text_field_list();

	assert_eq!(text_field_list.len(), 17);
	assert!(text_field_list.contains(&"hook".to_owned()));
	assert!(text_field_list.contains(&"caption_6".to_owned()));
	assert!(!text_field_list.contains(&"symbol".to_owned()));
}

#[test]
fn model_reads_the_real_repo() {
	let store = Store::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../chemistry"));

	let model = Chemistry.model(&store).unwrap();

	assert_eq!(model.name, "learn-chemistry");
}

#[test]
fn pull_goes_through_the_trait() {
	let note = NoteInfo {
		card_list: Vec::new(),
		field: BTreeMap::from([("hook".to_owned(), "Hard".to_owned())]),
		model_name: "learn-chemistry".to_owned(),
		modified: 1,
		note_id: 1,
		tag_list: Vec::new(),
	};
	let text = "hook = \"Strong\"\nid = \"iron\"\nkind = \"element\"\nname = \"Iron\"\n";

	assert_eq!(
		Chemistry.pull(text, &note).unwrap(),
		text.replace("Strong", "Hard")
	);
}

#[test]
fn adopt_goes_through_the_trait() {
	let directory = tempfile::tempdir().unwrap();
	fs::write(
		directory.path().join("index.tsv"),
		"id\tkind\tname\tsymbol\tnumber\twikipedia\n",
	)
	.unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let field = BTreeMap::from([
		("id".to_owned(), "zinc".to_owned()),
		("kind".to_owned(), "element".to_owned()),
		("name".to_owned(), "Zinc".to_owned()),
	]);

	let adoption = Chemistry.adopt(&store, &field).unwrap().unwrap();

	assert_eq!(adoption.id, "zinc");
	assert_eq!(adoption.media_list, []);
}

#[test]
fn order_is_per_note_through_the_trait() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let view = ItemView {
		field: BTreeMap::new(),
		id: "iron".to_owned(),
		media_list: Vec::new(),
		tag_list: Vec::new(),
		text: String::new(),
	};

	assert_eq!(
		Chemistry.order(&store, &[view]).unwrap(),
		CardOrder::ByNote(BTreeMap::from([("iron".to_owned(), 0)]))
	);
}
