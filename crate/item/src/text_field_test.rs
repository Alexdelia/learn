use std::collections::HashSet;

use crate::item::parse_item;
use crate::text_field::TextField;

const ITEM: &str = "id = \"iron\"\nkind = \"element\"\nname = \"Iron\"\nhook = \"Rusts.\"\n\n[[picture]]\nslot = 3\nkind = \"use\"\nfile = \"picture-3.jpg\"\ncaption = \"A rail\"\n";

#[test]
fn all_holds_every_field_once() {
	let name_set: HashSet<String> = TextField::ALL
		.iter()
		.map(|field| field.note_name())
		.collect();

	assert_eq!(name_set.len(), 17);
}

#[test]
fn note_name_is_snake_case() {
	assert_eq!(TextField::Name.note_name(), "name");
	assert_eq!(TextField::NameOrigin.note_name(), "name_origin");
	assert_eq!(TextField::DiscoveryWhere.note_name(), "discovery_where");
}

#[test]
fn caption_note_name() {
	let name_list: Vec<String> = (1..=6)
		.map(|slot| TextField::Caption(slot).note_name())
		.collect();

	assert_eq!(
		name_list,
		[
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
fn all_ends_with_caption_of_every_slot() {
	assert_eq!(
		TextField::ALL[11..],
		[
			TextField::Caption(1),
			TextField::Caption(2),
			TextField::Caption(3),
			TextField::Caption(4),
			TextField::Caption(5),
			TextField::Caption(6),
		]
	);
}

#[test]
fn caption_text_by_slot() {
	let item = parse_item(ITEM).unwrap();

	assert_eq!(item.text(TextField::Caption(3)), Some("A rail"));
	assert_eq!(item.text(TextField::Caption(2)), None);
}

#[test]
fn caption_is_required() {
	assert!(TextField::Caption(4).required());
}

#[test]
fn required_fields_are_name_hook_caption() {
	let required_list: Vec<TextField> = TextField::ALL
		.into_iter()
		.filter(|field| field.required())
		.collect();

	assert_eq!(
		required_list,
		[
			TextField::Name,
			TextField::Hook,
			TextField::Caption(1),
			TextField::Caption(2),
			TextField::Caption(3),
			TextField::Caption(4),
			TextField::Caption(5),
			TextField::Caption(6),
		]
	);
}

#[test]
fn name_variant_is_optional_text_field() {
	assert_eq!(TextField::NameVariant.note_name(), "name_variant");
	assert!(!TextField::NameVariant.required());
	assert_eq!(TextField::ALL[1], TextField::NameVariant);
}

#[test]
fn description_note_name_and_text() {
	assert_eq!(TextField::Description(3).note_name(), "description_3");
	assert!(!TextField::Description(3).required());
	assert!(!TextField::ALL.contains(&TextField::Description(3)));
}

#[test]
fn description_text_by_slot() {
	let item = parse_item(&format!("{ITEM}description = \"A rail line\"\n")).unwrap();

	assert_eq!(item.text(TextField::Description(3)), Some("A rail line"));
	assert_eq!(item.text(TextField::Description(2)), None);
}
