use item::PictureKind;

use crate::claim::ClaimScope;
use crate::item::parse_item;
use crate::kind::Kind;
use crate::status::UnStatus;

const WESTERN_SAHARA: &str = r#"id = "western_sahara"
kind = "territory"
controller = "Morocco"
host = ["Morocco"]
hook = "Disputed desert coast."
sources = ["https://example.org/ws"]
tags = ["africa"]

[name]
official = "Western Sahara"
variant = ["Sahrawi Republic"]

[population]
value = 600000
year = 2024
source = "https://example.org/pop"

[[claim]]
claimant = "Morocco"
scope = "whole"
state = "under UN process"
since = "1975"

[[claim]]
claimant = "Polisario"
scope = "whole"
state = "under UN process"
since = "1976"

[[picture]]
slot = 1
kind = "flag"
file = "picture-1.svg"
caption = "Flag"
source = "https://commons.example.org/flag"
author = "Someone"
license = "CC0"
"#;

const FRANCE: &str = r#"id = "france"
kind = "country"
un = "member"

[name]
official = "France"

[[capital]]
city = "Paris"
role = "official"

[recognition.count]
value = 193
year = 2024
source = "https://example.org/rec"
"#;

#[test]
fn parses_western_sahara() {
	let item = parse_item(WESTERN_SAHARA).unwrap();

	assert_eq!(item.id, "western_sahara");
	assert_eq!(item.kind, Kind::Territory);
	assert_eq!(item.name.official, "Western Sahara");
	assert_eq!(item.name.variant_list, ["Sahrawi Republic"]);
	assert_eq!(item.un, UnStatus::None);
	assert_eq!(item.controller.as_deref(), Some("Morocco"));
	assert_eq!(item.host_list, ["Morocco"]);
	assert_eq!(item.claim_list.len(), 2);
	assert_eq!(item.claim_list[1].claimant, "Polisario");
	assert_eq!(item.claim_list[1].scope, ClaimScope::Whole);
	assert_eq!(item.capital_list, []);
	assert_eq!(item.population.unwrap().value, 600_000);
	assert_eq!(item.picture_list[0].kind, PictureKind::Flag);
	assert_eq!(item.hook.as_deref(), Some("Disputed desert coast."));
	assert_eq!(item.tag_list, ["africa"]);
	assert_eq!(item.source_list, ["https://example.org/ws"]);
}

#[test]
fn parses_member_with_capital_and_recognition() {
	let item = parse_item(FRANCE).unwrap();

	assert_eq!(item.kind, Kind::Country);
	assert_eq!(item.un, UnStatus::Member);
	assert_eq!(item.capital_list[0].city, "Paris");
	assert_eq!(item.recognition.unwrap().count.value, 193);
	assert_eq!(item.population, None);
	assert_eq!(item.controller, None);
	assert_eq!(item.host_list, Vec::<String>::new());
	assert_eq!(item.picture_list, []);
	assert_eq!(item.hook, None);
}

#[test]
fn unknown_field_is_parse_error() {
	let error = parse_item(&format!("{FRANCE}\nmotto = \"x\"")).unwrap_err();

	assert_eq!(error.to_string().split_once(": ").unwrap().0, "item");
	assert!(error.to_string().contains("motto"));
}

#[test]
fn missing_name_is_parse_error() {
	let error = parse_item("id = \"x\"\nkind = \"country\"").unwrap_err();

	assert!(error.to_string().contains("name"));
}
