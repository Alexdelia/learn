use crate::item::parse_item;
use crate::text_field::TextField;
use crate::write::{Attribution, write_attribution, write_text};

const SAMPLE: &str = r#"# kept
id = "tungsten"
kind = "element"
name = "Tungsten"   # trailing
hook = "Heavy."
sources = ["https://example.org/a"]

[image]
file = "image.jpg"
caption = "A rod"
source = "https://commons.example.org/rod"
author = "Someone"
license = "CC BY 4.0"

[discovery]
who = "Elhuyar"
"#;

const TOMBI: &str = "id = \"tungsten\"\nkind = \"element\"\nname = \"Tungsten\"\nhook = \"Heavy.\"\nlink = { a = \"x\", b = \"y\" }\nsources = [\n\t\"https://example.org/a\",\n\t\"https://example.org/b\",\n]\n\n[image]\nfile = \"image.jpg\"\ncaption = \"A rod\"\n\n[discovery]\nwho = \"Elhuyar\"\nwhen = \"1783\"\n";

fn attribution() -> Attribution {
	Attribution {
		file: "image.png".to_owned(),
		source: "https://s".to_owned(),
		author: "A".to_owned(),
		license: "CC0".to_owned(),
	}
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
	let written = write_text(SAMPLE, TextField::Caption, "").unwrap();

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
fn write_attribution_keeps_caption() {
	let written = write_attribution(SAMPLE, &attribution()).unwrap();

	let item = parse_item(&written).unwrap();
	assert_eq!(item.image.caption, "A rod");
	assert_eq!(item.image.file, "image.png");
	assert_eq!(item.image.source, "https://s");
	assert_eq!(item.image.author, "A");
	assert_eq!(item.image.license, "CC0");
}

#[test]
fn write_attribution_adds_empty_caption_when_absent() {
	let text = SAMPLE.replace("caption = \"A rod\"\n", "");

	let written = write_attribution(&text, &attribution()).unwrap();

	assert_eq!(parse_item(&written).unwrap().image.caption, "");
	assert!(written.contains("caption = \"\""));
}

#[test]
fn write_attribution_creates_image_table() {
	let text = "id = \"x\"\n";

	let written = write_attribution(text, &attribution()).unwrap();

	assert!(written.contains("[image]\nfile = \"image.png\"\ncaption = \"\"\n"));
}

#[test]
fn write_attribution_rejects_non_table_image() {
	let error = write_attribution("image = 3\n", &attribution()).unwrap_err();

	assert_eq!(error.to_string(), "image: not a table");
}

#[test]
fn write_attribution_rejects_invalid_toml() {
	let error = write_attribution("x = ", &attribution()).unwrap_err();

	assert!(error.to_string().starts_with("item: "));
}

#[test]
fn write_text_round_trips_every_field() {
	for field in TextField::ALL {
		let written = write_text(SAMPLE, field, "value").unwrap();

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
