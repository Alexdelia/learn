use item::{Entry, Item, Kind, media_name, parse_item};
use subject::Subject as _;

use crate::chemistry::Chemistry;
use crate::note::{FIELD_LIST, fields};

const FULL: &str = r#"
hook = "Liquid metal"
id = "mercury"
kind = "element"
name = "Mercury"
name_origin = "Planet\nMercury"
number = 80
radioactive = true
symbol = "Hg"

[[picture]]
caption = "Quicksilver"
file = "picture-1.jpg"
kind = "pure"
slot = 1

[discovery]
who = "Ancients"
"#;

const TWO_PICTURE: &str = r#"
hook = "Rusts"
id = "iron"
kind = "element"
name = "Iron"

[[picture]]
caption = "Rail"
file = "picture-2.jpg"
kind = "use"
slot = 2

[[picture]]
caption = "Ore"
file = "picture-5.png"
kind = "nature"
slot = 5
"#;

const BARE: &str = r#"
hook = "Strong"
id = "silver"
kind = "element"
name = "Silver"
"#;

fn entry(kind: Kind, symbol: Option<&str>, number: Option<u16>) -> Entry {
	Entry {
		id: "x".to_owned(),
		kind,
		name: "X".to_owned(),
		number,
		symbol: symbol.map(str::to_owned),
		wikipedia: "X".to_owned(),
	}
}

fn field_of(text: &str, name: &str) -> String {
	let item = parse_item(text).unwrap();
	let map = fields(
		&item,
		&entry(item.kind, None, None),
		"rank",
		Chemistry.name().model,
	);
	map[name].clone()
}

#[test]
fn fields_hold_every_note_field() {
	let item: Item = parse_item(FULL).unwrap();
	let map = fields(
		&item,
		&entry(Kind::Element, None, None),
		"r",
		Chemistry.name().model,
	);
	let mut expected: Vec<&str> = FIELD_LIST.to_vec();
	expected.sort_unstable();

	assert_eq!(map.keys().map(String::as_str).collect::<Vec<_>>(), expected);
	assert_eq!(field_of(FULL, "id"), "mercury");
	assert_eq!(field_of(FULL, "kind"), "element");
	assert_eq!(field_of(FULL, "name"), "Mercury");
	assert_eq!(field_of(FULL, "symbol"), "Hg");
	assert_eq!(field_of(FULL, "number"), "80");
	assert_eq!(field_of(FULL, "radioactive"), "radioactive");
	assert_eq!(field_of(FULL, "name_origin"), "Planet<br>Mercury");
	assert_eq!(field_of(FULL, "discovery_who"), "Ancients");
	assert_eq!(field_of(FULL, "caption_1"), "Quicksilver");
}

#[test]
fn absent_optional_is_empty() {
	for name in [
		"symbol",
		"number",
		"composition",
		"name_origin",
		"discovery_who",
		"discovery_when",
		"discovery_where",
		"found_in",
		"uses",
		"radioactive",
		"known_for",
		"picture_1",
		"picture_kind_1",
		"caption_1",
	] {
		assert_eq!(field_of(BARE, name), "", "{name}");
	}
}

#[test]
fn radioactive_false_is_empty() {
	let text = format!("radioactive = false\n{BARE}");

	assert_eq!(field_of(&text, "radioactive"), "");
}

#[test]
fn picture_fields_per_slot() {
	assert_eq!(
		field_of(TWO_PICTURE, "picture_2"),
		"<img src=\"learn-chemistry-iron-2.jpg\">"
	);
	assert_eq!(field_of(TWO_PICTURE, "picture_kind_2"), "use");
	assert_eq!(field_of(TWO_PICTURE, "caption_2"), "Rail");
	assert_eq!(
		field_of(TWO_PICTURE, "picture_5"),
		"<img src=\"learn-chemistry-iron-5.png\">"
	);
	assert_eq!(field_of(TWO_PICTURE, "picture_kind_5"), "nature");
	for name in ["picture_1", "picture_kind_1", "caption_1", "picture_6"] {
		assert_eq!(field_of(TWO_PICTURE, name), "", "{name}");
	}
}

#[test]
fn field_list_order() {
	assert_eq!(
		FIELD_LIST,
		[
			"id",
			"kind",
			"name",
			"symbol",
			"number",
			"composition",
			"hook",
			"name_origin",
			"discovery_who",
			"discovery_when",
			"discovery_where",
			"found_in",
			"uses",
			"radioactive",
			"known_for",
			"rank",
			"picture_1",
			"picture_kind_1",
			"caption_1",
			"picture_2",
			"picture_kind_2",
			"caption_2",
			"picture_3",
			"picture_kind_3",
			"caption_3",
			"picture_4",
			"picture_kind_4",
			"caption_4",
			"picture_5",
			"picture_kind_5",
			"caption_5",
			"picture_6",
			"picture_kind_6",
			"caption_6",
			"name_variant",
		]
	);
}

#[test]
fn rank_field_is_label() {
	assert_eq!(field_of(BARE, "rank"), "rank");
}

#[test]
fn symbol_and_number_fall_back_to_index_entry() {
	let item = parse_item(BARE).unwrap();
	let map = fields(
		&item,
		&entry(Kind::Element, Some("Fe"), Some(26)),
		"r",
		Chemistry.name().model,
	);

	assert_eq!(&map["symbol"], "Fe");
	assert_eq!(&map["number"], "26");
}

#[test]
fn media_name_embeds_id_slot_and_extension() {
	assert_eq!(
		media_name(Chemistry.name().model, "iron", 3, "jpg"),
		"learn-chemistry-iron-3.jpg"
	);
}

#[test]
fn item_symbol_and_number_win_over_index_entry() {
	let item = parse_item(FULL).unwrap();
	let map = fields(
		&item,
		&entry(Kind::Element, Some("Fe"), Some(26)),
		"r",
		Chemistry.name().model,
	);

	assert_eq!(&map["symbol"], "Hg");
	assert_eq!(&map["number"], "80");
}

#[test]
fn name_variant_field_is_pushed() {
	let text = FULL.replace(
		"name = \"Mercury\"",
		"name = \"Mercury\"\nname_variant = \"Quicksilver\"",
	);

	assert_eq!(field_of(&text, "name_variant"), "Quicksilver");
	assert_eq!(field_of(FULL, "name_variant"), "");
}
