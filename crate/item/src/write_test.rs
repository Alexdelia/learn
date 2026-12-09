use crate::error::Error;
use crate::framing::Framing;
use crate::item::parse_item;
use crate::picture::Picture;
use crate::picture_kind::PictureKind;
use crate::text_field::TextField;
use crate::write::{write_picture, write_text};

const SAMPLE: &str = r#"# kept
id = "tungsten"
kind = "element"
name = "Tungsten"   # trailing
hook = "Heavy."
sources = ["https://example.org/a"]

[[picture]]
slot = 1
kind = "pure"
file = "picture-1.jpg"
caption = "A rod"
source = "https://commons.example.org/rod"
author = "Someone"
license = "CC BY 4.0"

[discovery]
who = "Elhuyar"
"#;

const TOMBI: &str = "id = \"tungsten\"\nkind = \"element\"\nname = \"Tungsten\"\nhook = \"Heavy.\"\nlink = { a = \"x\", b = \"y\" }\nsources = [\n\t\"https://example.org/a\",\n\t\"https://example.org/b\",\n]\n\n[[picture]]\nslot = 1\nkind = \"pure\"\nfile = \"picture-1.jpg\"\ncaption = \"A rod\"\n\n[discovery]\nwho = \"Elhuyar\"\nwhen = \"1783\"\n";

fn picture(slot: u8, caption: &str) -> Picture {
	Picture {
		author: "A".to_owned(),
		caption: caption.to_owned(),
		description: String::new(),
		file: format!("picture-{slot}.png"),
		framing: None,
		kind: PictureKind::Nature,
		license: "CC0".to_owned(),
		slot,
		source: "https://s".to_owned(),
	}
}

fn slot_list(text: &str) -> Vec<u8> {
	parse_item(text)
		.unwrap()
		.picture_list
		.iter()
		.map(|entry| entry.slot)
		.collect()
}

#[test]
fn write_text_changes_only_that_value() {
	let written = write_text(SAMPLE, TextField::Hook, "Very heavy.").unwrap();

	assert_eq!(written, SAMPLE.replace("Heavy.", "Very heavy."));
}

#[test]
fn write_text_keeps_value_comment() {
	let written = write_text(SAMPLE, TextField::Name, "W").unwrap();

	assert_eq!(written, SAMPLE.replace("\"Tungsten\"", "\"W\""));
}

#[test]
fn write_text_adds_missing_key() {
	let written = write_text(SAMPLE, TextField::Uses, "filaments").unwrap();

	assert_eq!(
		parse_item(&written).unwrap().uses.as_deref(),
		Some("filaments")
	);
	assert!(written.starts_with("# kept\nid = \"tungsten\""));
}

#[test]
fn write_text_sets_name_variant() {
	let written = write_text(SAMPLE, TextField::NameVariant, "Wolfram").unwrap();

	assert_eq!(
		parse_item(&written).unwrap().name_variant.as_deref(),
		Some("Wolfram")
	);
	assert!(written.starts_with("# kept\nid = \"tungsten\""));
	assert!(written.contains("name = \"Tungsten\"   # trailing\n"));
	assert!(written.contains("[discovery]\nwho = \"Elhuyar\"\n"));
}

#[test]
fn write_text_adds_missing_table() {
	let text = SAMPLE.replace("[discovery]\nwho = \"Elhuyar\"\n", "");

	let written = write_text(&text, TextField::DiscoveryWhere, "Spain").unwrap();

	let discovery = parse_item(&written).unwrap().discovery.unwrap();
	assert_eq!(discovery.place.as_deref(), Some("Spain"));
	assert_eq!(discovery.who, None);
}

#[test]
fn write_text_sets_nested_key() {
	let written = write_text(SAMPLE, TextField::DiscoveryWhen, "1783").unwrap();

	let discovery = parse_item(&written).unwrap().discovery.unwrap();
	assert_eq!(discovery.when.as_deref(), Some("1783"));
	assert_eq!(discovery.who.as_deref(), Some("Elhuyar"));
}

#[test]
fn empty_value_removes_key() {
	let written = write_text(SAMPLE, TextField::Caption(1), "").unwrap();

	assert_eq!(written, SAMPLE.replace("caption = \"A rod\"\n", ""));
}

#[test]
fn last_discovery_key_removes_table() {
	let written = write_text(SAMPLE, TextField::DiscoveryWho, "").unwrap();

	assert_eq!(
		written,
		SAMPLE.replace("\n[discovery]\nwho = \"Elhuyar\"\n", "")
	);
	assert!(parse_item(&written).unwrap().discovery.is_none());
}

#[test]
fn empty_value_without_table_changes_nothing() {
	let text = SAMPLE.replace("\n[discovery]\nwho = \"Elhuyar\"\n", "");

	let written = write_text(&text, TextField::DiscoveryWho, "").unwrap();

	assert_eq!(written, text);
}

#[test]
fn empty_value_removes_empty_table() {
	let text = SAMPLE.replace("who = \"Elhuyar\"\n", "");

	let written = write_text(&text, TextField::DiscoveryWhen, "").unwrap();

	assert!(!written.contains("discovery"));
}

#[test]
fn write_text_keeps_utf8() {
	let written = write_text(SAMPLE, TextField::DiscoveryWho, "W\u{f6}hler").unwrap();

	let discovery = parse_item(&written).unwrap().discovery.unwrap();
	assert_eq!(discovery.who.as_deref(), Some("W\u{f6}hler"));
	assert!(written.contains("W\u{f6}hler"));
}

#[test]
fn write_text_escapes_quotes() {
	let written = write_text(SAMPLE, TextField::Hook, "say \"hi\"\nnow").unwrap();

	assert_eq!(parse_item(&written).unwrap().hook, "say \"hi\"\nnow");
}

#[test]
fn write_text_rejects_invalid_toml() {
	let error = write_text("x = ", TextField::Hook, "a").unwrap_err();

	assert!(error.to_string().starts_with("item: "));
}

#[test]
fn write_text_rejects_non_table_parent() {
	let error = write_text("discovery = 3\n", TextField::DiscoveryWho, "a").unwrap_err();

	assert_eq!(error.to_string(), "discovery: not a table");
}

#[test]
fn write_picture_adds_entry_in_slot_order() {
	let text = write_picture(SAMPLE, &picture(3, "Third")).unwrap();

	let written = write_picture(&text, &picture(2, "Second")).unwrap();

	assert_eq!(slot_list(&written), [1, 2, 3]);
	assert!(written.starts_with("# kept\nid = \"tungsten\""));
	let first = written.find("slot = 1").unwrap();
	let second = written.find("slot = 2").unwrap();
	let third = written.find("slot = 3").unwrap();
	assert!(first < second && second < third, "{written}");
}

#[test]
fn write_picture_keeps_comments_of_other_entries() {
	let text = "id = \"x\"\n\n# first photo\n[[picture]]\nslot = 1\ncaption = \"Ore\" # checked\n\n[[picture]]\nslot = 3\ncaption = \"Rail\" # third note\n";

	let written = write_picture(text, &picture(2, "Second")).unwrap();

	assert!(
		written.contains("# first photo\n[[picture]]\nslot = 1\n"),
		"{written}"
	);
	assert!(
		written.contains("caption = \"Ore\" # checked\n"),
		"{written}"
	);
	assert!(
		written.contains("caption = \"Rail\" # third note\n"),
		"{written}"
	);
}

#[test]
fn write_picture_sorts_hand_ordered_entries() {
	let text = "id = \"x\"\n\n[[picture]]\nslot = 3\n\n[[picture]]\nslot = 1\n";

	let written = write_picture(text, &picture(2, "Second")).unwrap();

	let first = written.find("slot = 1").unwrap();
	let second = written.find("slot = 2").unwrap();
	let third = written.find("slot = 3").unwrap();
	assert!(first < second && second < third, "{written}");
}

#[test]
fn write_picture_replaces_same_slot_keeping_caption() {
	let written = write_picture(SAMPLE, &picture(1, "")).unwrap();

	let item = parse_item(&written).unwrap();
	assert_eq!(item.picture_list, [picture(1, "A rod")]);
	assert!(written.starts_with("# kept\nid = \"tungsten\""));
}

#[test]
fn write_picture_with_caption_replaces_caption() {
	let written = write_picture(SAMPLE, &picture(1, "A wire")).unwrap();

	assert_eq!(
		parse_item(&written).unwrap().picture_list,
		[picture(1, "A wire")]
	);
}

#[test]
fn write_picture_on_item_without_picture() {
	let text = "id = \"x\"\n";

	let written = write_picture(text, &picture(2, "")).unwrap();

	assert_eq!(
		written,
		"id = \"x\"\n\n[[picture]]\nslot = 2\nkind = \"nature\"\nfile = \"picture-2.png\"\ncaption = \"\"\nsource = \"https://s\"\nauthor = \"A\"\nlicense = \"CC0\"\n"
	);
}

#[test]
fn write_picture_rejects_non_array_picture() {
	for text in ["picture = 3\n", "[picture]\nslot = 1\n"] {
		let error = write_picture(text, &picture(1, "")).unwrap_err();

		assert_eq!(
			error.to_string(),
			"picture: not an array of tables",
			"{text}"
		);
	}
}

#[test]
fn write_picture_rejects_invalid_toml() {
	let error = write_picture("x = ", &picture(1, "")).unwrap_err();

	assert!(error.to_string().starts_with("item: "));
}

#[test]
fn write_text_sets_caption_of_slot() {
	let text = write_picture(SAMPLE, &picture(3, "Third")).unwrap();

	let written = write_text(&text, TextField::Caption(3), "A lamp").unwrap();

	assert_eq!(written, text.replace("\"Third\"", "\"A lamp\""));
}

#[test]
fn write_text_caption_of_absent_slot_is_error() {
	for text in [SAMPLE, "id = \"x\"\n"] {
		let error = write_text(text, TextField::Caption(2), "A lamp").unwrap_err();

		assert_eq!(
			error,
			Error::Parse {
				message: "no such slot".to_owned(),
				what: "picture 2".to_owned(),
			}
		);
	}
}

#[test]
fn write_text_caption_rejects_non_array_picture() {
	let error = write_text("picture = 3\n", TextField::Caption(1), "x").unwrap_err();

	assert_eq!(error.to_string(), "picture: not an array of tables");
}

#[test]
fn write_text_round_trips_every_field() {
	let every_slot = (2..=6).fold(SAMPLE.to_owned(), |text, slot| {
		write_picture(&text, &picture(slot, "x")).unwrap()
	});
	for field in TextField::ALL {
		let written = write_text(&every_slot, field, "value").unwrap();

		assert_eq!(
			parse_item(&written).unwrap().text(field),
			Some("value"),
			"{field:?}"
		);
	}
}

#[test]
fn tombi_shaped_text_changes_only_top_level_value() {
	let written = write_text(TOMBI, TextField::Hook, "Dense.").unwrap();

	assert_eq!(written, TOMBI.replace("\"Heavy.\"", "\"Dense.\""));
}

#[test]
fn tombi_shaped_text_changes_only_discovery_value() {
	let written = write_text(TOMBI, TextField::DiscoveryWho, "Wohler").unwrap();

	assert_eq!(written, TOMBI.replace("\"Elhuyar\"", "\"Wohler\""));
}

#[test]
fn description_written_in_slot_table() {
	let written = write_text(SAMPLE, TextField::Description(1), "A long rod.").unwrap();

	assert_eq!(
		written,
		SAMPLE.replace(
			"license = \"CC BY 4.0\"\n",
			"license = \"CC BY 4.0\"\ndescription = \"A long rod.\"\n"
		)
	);
	assert_eq!(
		parse_item(&written)
			.unwrap()
			.picture(1)
			.unwrap()
			.description,
		"A long rod."
	);
}

#[test]
fn empty_description_removed() {
	let with = write_text(SAMPLE, TextField::Description(1), "A long rod.").unwrap();

	let written = write_text(&with, TextField::Description(1), "").unwrap();

	assert_eq!(written, SAMPLE);
}

#[test]
fn description_of_missing_slot_is_error() {
	let error = write_text(SAMPLE, TextField::Description(4), "x").unwrap_err();

	assert!(error.to_string().contains("no such slot"));
}

#[test]
fn write_picture_writes_framing_and_description_when_set() {
	let mut entry = picture(2, "");
	entry.description = "Where it is.".to_owned();
	entry.framing = Some(Framing::Globe);

	let written = write_picture(SAMPLE, &entry).unwrap();

	let parsed = parse_item(&written).unwrap();
	assert_eq!(parsed.picture(2).unwrap().framing, Some(Framing::Globe));
	assert_eq!(parsed.picture(2).unwrap().description, "Where it is.");
}

#[test]
fn write_picture_omits_empty_description_and_framing() {
	let written = write_picture(SAMPLE, &picture(2, "")).unwrap();

	assert!(!written.contains("description"));
	assert!(!written.contains("framing"));
}
