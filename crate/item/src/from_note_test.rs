extern crate alloc;

use alloc::collections::BTreeMap;

use crate::from_note::item_from_note;
use crate::item::{Discovery, parse_item};
use crate::kind::Kind;
use crate::note_picture::NotePicture;
use crate::picture::Picture;
use crate::picture_kind::PictureKind;

fn field(entry_list: &[(&str, &str)]) -> BTreeMap<String, String> {
	entry_list
		.iter()
		.map(|&(key, value)| (key.to_owned(), value.to_owned()))
		.collect()
}

fn zinc() -> BTreeMap<String, String> {
	field(&[
		("id", "zinc"),
		("kind", "element"),
		("name", "Zinc"),
		("name_variant", "Spelter"),
		("symbol", "Zn"),
		("number", "30"),
		("hook", "<b>Galvanised</b> steel &amp; brass<br>"),
		("composition", ""),
		("name_origin", "German <i>Zacke</i>"),
		("discovery_who", "Marggraf"),
		("discovery_when", "1746"),
		("discovery_where", ""),
		("found_in", "sphalerite"),
		("uses", "<div>coating</div>"),
		("known_for", ""),
		("radioactive", ""),
		("rank", "<span>3</span>"),
	])
}

#[test]
fn item_from_note_round_trips_text_fields() {
	let item = parse_item(&item_from_note(&zinc()).unwrap().text).unwrap();

	assert_eq!(item.id, "zinc");
	assert_eq!(item.kind, Kind::Element);
	assert_eq!(item.name, "Zinc");
	assert_eq!(item.name_variant.as_deref(), Some("Spelter"));
	assert_eq!(item.symbol.as_deref(), Some("Zn"));
	assert_eq!(item.number, Some(30));
	assert_eq!(item.hook, "Galvanised steel & brass");
	assert_eq!(item.composition, None);
	assert_eq!(item.name_origin.as_deref(), Some("German Zacke"));
	assert_eq!(
		item.discovery,
		Some(Discovery {
			place: None,
			when: Some("1746".to_owned()),
			who: Some("Marggraf".to_owned()),
		})
	);
	assert_eq!(item.found_in.as_deref(), Some("sphalerite"));
	assert_eq!(item.uses.as_deref(), Some("coating"));
	assert_eq!(item.radioactive, None);
	assert_eq!(item.picture_list, []);
	assert_eq!(item.sources, Vec::<String>::new());
}

#[test]
fn item_from_note_starts_with_identity() {
	let text = item_from_note(&zinc()).unwrap().text;

	assert!(
		text.starts_with(
			"id = \"zinc\"\nkind = \"element\"\nname = \"Zinc\"\nsymbol = \"Zn\"\nnumber = 30\nsources = []\n"
		),
		"{text}"
	);
}

#[test]
fn item_from_note_keeps_radioactive_and_skips_empty_identity() {
	let mut note = field(&[
		("id", "silver"),
		("kind", "element"),
		("name", "Silver"),
		("radioactive", "radioactive"),
		("hook", "Bells"),
	]);
	let _absent = note.insert("symbol".to_owned(), String::new());

	let item = parse_item(&item_from_note(&note).unwrap().text).unwrap();

	assert_eq!(item.kind, Kind::Element);
	assert_eq!(item.radioactive, Some(true));
	assert_eq!(item.symbol, None);
	assert_eq!(item.number, None);
}

#[test]
fn item_from_note_writes_picture_entry() {
	let mut note = zinc();
	note.extend(field(&[
		("picture_2", "<img src=\"phone.jpeg\">"),
		("picture_kind_2", "use"),
		("caption_2", "Roof <b>sheet</b>"),
	]));

	let note_item = item_from_note(&note).unwrap();

	assert_eq!(
		note_item.picture_list,
		[NotePicture {
			file: "picture-2.jpg".to_owned(),
			slot: 2,
			source: "phone.jpeg".to_owned(),
		}]
	);
	let item = parse_item(&note_item.text).unwrap();

	assert_eq!(
		item.picture_list,
		[Picture {
			author: String::new(),
			caption: "Roof sheet".to_owned(),
			description: String::new(),
			file: "picture-2.jpg".to_owned(),
			framing: None,
			kind: PictureKind::Use,
			license: String::new(),
			slot: 2,
			source: String::new(),
		}]
	);
}

#[test]
fn bad_kind_number_or_picture_is_error() {
	for (key, value, message) in [
		("kind", "rock", "kind: unknown kind rock"),
		("number", "thirty", "number: invalid digit found in string"),
		("picture_1", "no image", "picture_1: no <img src=\"...\">"),
		(
			"picture_kind_1",
			"",
			"picture_kind_1: unknown picture kind ",
		),
	] {
		let mut note = zinc();
		note.extend(field(&[
			("picture_1", "<img src=\"a.png\">"),
			("picture_kind_1", "pure"),
		]));
		let _replaced = note.insert(key.to_owned(), value.to_owned());

		let error = item_from_note(&note).unwrap_err();

		assert_eq!(error.to_string(), message);
	}
}

#[test]
fn item_from_note_entry_takes_identity_with_empty_wikipedia() {
	let entry = item_from_note(&zinc()).unwrap().entry;

	assert_eq!(entry.id, "zinc");
	assert_eq!(entry.kind, Kind::Element);
	assert_eq!(entry.name, "Zinc");
	assert_eq!(entry.symbol.as_deref(), Some("Zn"));
	assert_eq!(entry.number, Some(30));
	assert_eq!(entry.wikipedia, "");
}

#[test]
fn item_from_note_rejects_empty_kind() {
	let mut note = zinc();
	let _replaced = note.insert("kind".to_owned(), String::new());

	let error = item_from_note(&note).unwrap_err();

	assert_eq!(error.to_string(), "kind: unknown kind ");
}
