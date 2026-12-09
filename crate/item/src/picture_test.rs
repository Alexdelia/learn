use crate::framing::Framing;
use crate::item::parse_item;
use crate::picture::{SLOT_LIST, picture_file_prefix, slot_range};
use crate::picture_kind::PictureKind;

const HEAD: &str = "id = \"iron\"\nkind = \"element\"\nname = \"Iron\"\nhook = \"Rusts.\"\n";

const TWO_PICTURE: &str = r#"
[[picture]]
slot = 1
kind = "nature"
file = "picture-1.jpg"
caption = "Red ore"
source = "https://s/1"
author = "A"
license = "CC0"

[[picture]]
slot = 3
kind = "use"
file = "picture-3.jpg"
"#;

#[test]
fn parses_picture_list() {
	let item = parse_item(&format!("{HEAD}{TWO_PICTURE}")).unwrap();

	assert_eq!(item.picture_list.len(), 2);
	let first = item.picture(1).unwrap();
	assert_eq!(first.kind, PictureKind::Nature);
	assert_eq!(first.file, "picture-1.jpg");
	assert_eq!(first.caption, "Red ore");
	assert_eq!(first.source, "https://s/1");
	assert_eq!(first.author, "A");
	assert_eq!(first.license, "CC0");
	let third = item.picture(3).unwrap();
	assert_eq!(third.kind, PictureKind::Use);
	assert_eq!(third.caption, "");
	assert_eq!(third.author, "");
	assert!(item.picture(2).is_none());
}

#[test]
fn item_without_picture_parses() {
	let item = parse_item(HEAD).unwrap();

	assert_eq!(item.picture_list, []);
	assert!(item.picture(1).is_none());
}

#[test]
fn image_table_is_unknown_key() {
	let text = format!("{HEAD}\n[image]\nfile = \"image.jpg\"\n");

	let error = parse_item(&text).unwrap_err();

	assert!(error.to_string().contains("unknown field"), "{error}");
}

#[test]
fn picture_unknown_key_is_error() {
	let text = format!("{HEAD}{TWO_PICTURE}").replace("slot = 3", "slot = 3\nwidth = 500");

	let error = parse_item(&text).unwrap_err();

	assert!(error.to_string().contains("unknown field"), "{error}");
}

#[test]
fn picture_unknown_kind_is_error() {
	let text = format!("{HEAD}{TWO_PICTURE}").replace("\"use\"", "\"ore\"");

	let error = parse_item(&text).unwrap_err();

	assert!(error.to_string().contains("unknown variant"), "{error}");
}

#[test]
fn picture_file_prefix_names_slot_and_dot() {
	assert_eq!(picture_file_prefix(1), "picture-1.");
	assert_eq!(picture_file_prefix(6), "picture-6.");
}

#[test]
fn slot_range_spans_slot_list() {
	let range = slot_range();

	assert_eq!(range, 1..=6);
	assert!(SLOT_LIST.iter().all(|slot| range.contains(slot)));
}

#[test]
fn description_and_framing_default_empty() {
	let item = parse_item(&format!("{HEAD}{TWO_PICTURE}")).unwrap();

	let first = item.picture(1).unwrap();
	assert_eq!(first.description, "");
	assert_eq!(first.framing, None);
}

#[test]
fn framing_parses_inset() {
	let text = format!("{HEAD}{TWO_PICTURE}").replace(
		"slot = 3",
		"slot = 3\nframing = \"inset\"\ndescription = \"A tram\"",
	);

	let item = parse_item(&text).unwrap();

	let third = item.picture(3).unwrap();
	assert_eq!(third.framing, Some(Framing::Inset));
	assert_eq!(third.description, "A tram");
}
