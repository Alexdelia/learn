use item::PictureKind;

use crate::claim::ClaimScope;
use crate::driving::Driving;
use crate::item::parse_item;
use crate::kind::Kind;
use crate::status::UnStatus;
use crate::tenth::Tenth;
use crate::world_rank::WorldRank;

const WESTERN_SAHARA: &str = r#"id = "western_sahara"
kind = "territory"
controller = "Morocco"
host = ["Morocco"]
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

const SWITZERLAND: &str = r#"id = "switzerland"
kind = "country"
demonym = "Swiss"
driving = "right"
script = ["Latin"]

[name]
official = "Switzerland"
local = ["Schweiz", "Suisse"]

[area]
value = 41285
year = 2024
source = "https://example.org/area"

[world_rank]
population = 99
area = 132

[code]
alpha_2 = "CH"
source = "https://example.org/code"

[[currency]]
name = "Swiss franc"
code = "CHF"

[independence]
date = "1291"
from = "Holy Roman Empire"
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

#[test]
fn hook_refused() {
	let error = parse_item(&format!("{FRANCE}\nhook = \"x\"")).unwrap_err();

	assert!(error.to_string().contains("hook"));
}

#[test]
fn parses_identity_and_figure_fields() {
	let item = parse_item(SWITZERLAND).unwrap();

	assert_eq!(item.demonym.as_deref(), Some("Swiss"));
	assert_eq!(item.driving, Some(Driving::Right));
	assert_eq!(item.script_list, ["Latin"]);
	assert_eq!(item.name.local_list, ["Schweiz", "Suisse"]);
	assert_eq!(item.area.unwrap().value, Tenth(412_850));
	assert_eq!(item.world_rank.area, Some(132));
	assert_eq!(item.code.unwrap().alpha_2.as_deref(), Some("CH"));
	assert_eq!(item.currency_list[0].name, "Swiss franc");
	assert_eq!(item.independence.unwrap().date, "1291");
}

#[test]
fn identity_and_figure_fields_are_optional() {
	let item = parse_item(FRANCE).unwrap();

	assert_eq!(item.demonym, None);
	assert_eq!(item.driving, None);
	assert_eq!(item.script_list, Vec::<String>::new());
	assert_eq!(item.area, None);
	assert_eq!(item.world_rank, WorldRank::default());
	assert_eq!(item.code, None);
	assert_eq!(item.currency_list, []);
	assert_eq!(item.independence, None);
}

#[test]
fn area_takes_one_decimal() {
	let vatican = SWITZERLAND.replace("value = 41285", "value = 0.4");

	assert_eq!(parse_item(&vatican).unwrap().area.unwrap().value, Tenth(4));
}

#[test]
fn wikipedia_title_is_optional() {
	let titled = FRANCE.replace("un = \"member\"", "un = \"member\"\nwikipedia = \"France\"");

	assert_eq!(
		parse_item(&titled).unwrap().wikipedia.as_deref(),
		Some("France")
	);
	assert_eq!(parse_item(FRANCE).unwrap().wikipedia, None);
}
