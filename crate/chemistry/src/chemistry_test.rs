use std::path::Path;

use store::Store;
use subject::{Subject as _, SubjectName};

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
