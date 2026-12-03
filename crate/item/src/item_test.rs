use crate::item::parse_item;
use crate::kind::Kind;
use crate::picture_kind::PictureKind;
use crate::text_field::TextField;

const FULL: &str = r#"id = "tungsten"
kind = "element"
name = "Tungsten"
hook = "Highest melting point of any metal."
sources = ["https://example.org/a", "https://example.org/b"]
symbol = "W"
number = 74
composition = "none"
name_origin = "Swedish for heavy stone"
found_in = "wolframite"
uses = "filaments"
radioactive = false
known_for = "melting point"
tags = ["metal", "swedish"]

[[picture]]
slot = 1
kind = "pure"
file = "picture-1.jpg"
caption = "A rod"
source = "https://commons.example.org/rod"
author = "Someone"
license = "CC BY 4.0"

[discovery]
who = "Elhuyar brothers"
when = "1783"
where = "Spain"
"#;

const MINIMAL: &str = r#"id = "iron"
kind = "element"
name = "Iron"
hook = "Rusts."
sources = ["https://example.org/iron"]

[[picture]]
slot = 1
kind = "nature"
file = "picture-1.jpg"
caption = "Ore"
source = "https://commons.example.org/iron"
author = "Someone"
license = "CC0"
"#;

#[test]
fn parses_full_item() {
	let item = parse_item(FULL).unwrap();

	assert_eq!(item.id, "tungsten");
	assert_eq!(item.kind, Kind::Element);
	assert_eq!(item.name, "Tungsten");
	assert_eq!(item.hook, "Highest melting point of any metal.");
	let picture = item.picture(1).unwrap();
	assert_eq!(picture.kind, PictureKind::Pure);
	assert_eq!(picture.file, "picture-1.jpg");
	assert_eq!(picture.caption, "A rod");
	assert_eq!(picture.source, "https://commons.example.org/rod");
	assert_eq!(picture.author, "Someone");
	assert_eq!(picture.license, "CC BY 4.0");
	assert_eq!(item.sources.len(), 2);
	assert_eq!(item.symbol.as_deref(), Some("W"));
	assert_eq!(item.number, Some(74));
	assert_eq!(item.composition.as_deref(), Some("none"));
	assert_eq!(item.name_origin.as_deref(), Some("Swedish for heavy stone"));
	assert_eq!(item.found_in.as_deref(), Some("wolframite"));
	assert_eq!(item.uses.as_deref(), Some("filaments"));
	assert_eq!(item.radioactive, Some(false));
	assert_eq!(item.known_for.as_deref(), Some("melting point"));
	assert_eq!(item.tags, ["metal", "swedish"]);
	assert!(item.discovery.is_some());
}

#[test]
fn parses_minimal_item() {
	let item = parse_item(MINIMAL).unwrap();

	assert_eq!(item.symbol, None);
	assert_eq!(item.number, None);
	assert_eq!(item.composition, None);
	assert_eq!(item.name_origin, None);
	assert!(item.discovery.is_none());
	assert_eq!(item.found_in, None);
	assert_eq!(item.uses, None);
	assert_eq!(item.radioactive, None);
	assert_eq!(item.known_for, None);
	assert_eq!(item.tags, Vec::<String>::new());
}

#[test]
fn discovery_where_maps_to_place() {
	let discovery = parse_item(FULL).unwrap().discovery.unwrap();

	assert_eq!(discovery.who.as_deref(), Some("Elhuyar brothers"));
	assert_eq!(discovery.when.as_deref(), Some("1783"));
	assert_eq!(discovery.place.as_deref(), Some("Spain"));
}

#[test]
fn text_reads_each_field() {
	let item = parse_item(FULL).unwrap();

	let expected = [
		(TextField::Name, "Tungsten"),
		(TextField::Hook, "Highest melting point of any metal."),
		(TextField::Composition, "none"),
		(TextField::NameOrigin, "Swedish for heavy stone"),
		(TextField::DiscoveryWho, "Elhuyar brothers"),
		(TextField::DiscoveryWhen, "1783"),
		(TextField::DiscoveryWhere, "Spain"),
		(TextField::FoundIn, "wolframite"),
		(TextField::Uses, "filaments"),
		(TextField::KnownFor, "melting point"),
		(TextField::Caption(1), "A rod"),
	];
	for (field, value) in expected {
		assert_eq!(item.text(field), Some(value), "{field:?}");
	}
}

#[test]
fn text_is_none_for_absent_optional() {
	let item = parse_item(MINIMAL).unwrap();

	assert_eq!(item.text(TextField::Composition), None);
	assert_eq!(item.text(TextField::DiscoveryWho), None);
	assert_eq!(item.text(TextField::Hook), Some("Rusts."));
}

#[test]
fn missing_hook_is_error() {
	let error = parse_item("id = \"x\"\nkind = \"element\"\nname = \"X\"\n").unwrap_err();

	assert!(error.to_string().starts_with("item: "));
}

#[test]
fn unknown_key_is_error() {
	for text in [
		MINIMAL.replace("hook =", "found-in = \"ore\"\nhook ="),
		MINIMAL.replace("file =", "fil = \"x\"\nfile ="),
		format!("{MINIMAL}\n[discovery]\nyear = \"1783\"\n"),
	] {
		let error = parse_item(&text).unwrap_err();

		assert!(error.to_string().contains("unknown field"), "{text}");
	}
}

#[test]
fn item_reads_name_variant() {
	let text = FULL.replace(
		"name = \"Tungsten\"\n",
		"name = \"Tungsten\"\nname_variant = \"Wolfram\"\n",
	);

	let item = parse_item(&text).unwrap();

	assert_eq!(item.name_variant.as_deref(), Some("Wolfram"));
	assert_eq!(item.text(TextField::NameVariant), Some("Wolfram"));
	assert_eq!(parse_item(MINIMAL).unwrap().name_variant, None);
}
