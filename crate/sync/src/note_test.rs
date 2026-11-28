use item::{Entry, Item, Kind, parse_item};

use crate::note::{FIELD_LIST, fields, media_name};

const FULL: &str = r#"
hook = "Liquid metal"
id = "mercury"
kind = "element"
name = "Mercury"
name_origin = "Planet\nMercury"
number = 80
radioactive = true
symbol = "Hg"

[image]
caption = "Quicksilver"
file = "image.jpg"

[discovery]
who = "Ancients"
"#;

const BARE: &str = r#"
hook = "Strong"
id = "steel"
kind = "alloy"
name = "Steel"

[image]
file = "image.jpg"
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
	let map = fields(&item, &entry(item.kind, None, None), "rank", "m.jpg");
	map[name].clone()
}

#[test]
fn fields_hold_every_note_field() {
	let item: Item = parse_item(FULL).unwrap();
	let map = fields(&item, &entry(Kind::Element, None, None), "r", "m.jpg");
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
	assert_eq!(field_of(FULL, "caption"), "Quicksilver");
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
		"caption",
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
fn image_field_is_img_tag() {
	assert_eq!(field_of(BARE, "image"), "<img src=\"m.jpg\">");
}

#[test]
fn rank_field_is_label() {
	assert_eq!(field_of(BARE, "rank"), "rank");
}

#[test]
fn symbol_and_number_fall_back_to_index_entry() {
	let item = parse_item(BARE).unwrap();
	let map = fields(&item, &entry(Kind::Element, Some("Fe"), Some(26)), "r", "m");

	assert_eq!(&map["symbol"], "Fe");
	assert_eq!(&map["number"], "26");
}

#[test]
fn media_name_embeds_id_and_extension() {
	assert_eq!(media_name("iron", "jpg"), "learn-chemistry-iron.jpg");
}

#[test]
fn item_symbol_and_number_win_over_index_entry() {
	let item = parse_item(FULL).unwrap();
	let map = fields(&item, &entry(Kind::Element, Some("Fe"), Some(26)), "r", "m");

	assert_eq!(&map["symbol"], "Hg");
	assert_eq!(&map["number"], "80");
}
