use crate::field::{field_list, field_map};
use crate::item::parse_item;

const FRANCE: &str = r#"id = "france"
kind = "country"
un = "member"
demonym = "French"
driving = "right"
script = ["Latin"]

[name]
official = "France"
long = "French Republic"
variant = ["Republic of France", "La France"]
former = ["Gaul"]
local = ["R\u00e9publique fran\u00e7aise", "France & Co"]

[area]
value = 551695
year = 2024
source = "https://example.org/area?a=1&b=2"

[world_rank]
population = 23
area = 49

[code]
alpha_2 = "FR"
alpha_3 = "FRA"
tld = [".fr"]
ioc = "FRA"
phone = "+33"
vehicle = "F"
source = "https://www.wikidata.org/wiki/Q142"

[[currency]]
name = "Euro"
code = "EUR"
symbol = "\u20ac"

[[currency]]
name = "CFP franc"
code = "XPF"

[independence]
date = "1291"
from = "Holy Roman Empire"

[language]
official = ["French"]
second = ["English"]
minority = ["Breton", "Basque"]
source = "https://law"

[[language.spoken]]
name = "French"
share = 87.5
year = 2021
source = "https://census"

[[language.spoken]]
name = "Arabic"
share = 4.0
year = 2021
source = "https://census"

[[religion]]
group = "unaffiliated"
share = 30.0
year = 2020
source = "https://pew"

[[religion]]
group = "christian"
share = 50.0
year = 2020
source = "https://pew"

[[religion]]
group = "muslim"
share = 8.5
year = 2020
source = "https://pew"

[[capital]]
city = "Paris"
role = "official"

[population]
value = 68373433
year = 2025
source = "https://example.org/pop?a=1&b=2"

[outline]
file = "outline.svg"
source = "https://www.naturalearthdata.com/downloads/10m-cultural-vectors/10m-admin-0-details/"

[[picture]]
slot = 1
kind = "flag"
file = "picture-1.svg"
description = "Three <vertical> bands\nof colour"

[[picture]]
slot = 4
kind = "map"
file = "picture-4.png"
framing = "globe"
"#;

const LANDMARK: &str = r#"id = "switzerland"
kind = "country"

[name]
official = "Switzerland"

[[picture]]
slot = 3
kind = "landmark"
file = "picture-3.jpg"
caption = "Matterhorn"
description = "Pyramid peak & icon"
"#;

const KURDISTAN: &str = r#"id = "kurdistan"
kind = "movement"
host = ["Turkey", "Iraq", "Iran", "Syria"]
script = ["Latin", "Arabic"]

[name]
official = "Kurdistan"
"#;

const SOUTH_AFRICA: &str = r#"id = "south_africa"
kind = "country"
un = "member"

[name]
official = "South Africa"

[[capital]]
city = "Pretoria"
role = "executive"

[[capital]]
city = "Cape Town"
role = "legislative"

[[capital]]
city = "Bloemfontein"
role = "judicial"
note = "seat of the court"

[[capital]]
city = "Jerusalem"
role = "official"
note = "disputed"
"#;

const WESTERN_SAHARA: &str = r#"id = "western_sahara"
kind = "territory"
controller = "Morocco"
host = ["Morocco"]

[name]
official = "Western Sahara"

[[host_share]]
host = "Morocco"
population = 1.6
area = 37.0
year = 2024
source = "https://s"

[[claim]]
claimant = "Morocco"
scope = "whole"
state = "under UN process"
since = "1975"

[[claim]]
claimant = "Polisario"
scope = "part"
state = "disputed"
since = "1976"
"#;

const KOSOVO: &str = r#"id = "kosovo"
kind = "country"

[name]
official = "Kosovo"

[recognition]
not_recognized_by = ["Serbia", "Russia"]

[recognition.count]
value = 113
year = 2024
source = "https://example.org/rec"
"#;

const CATALONIA: &str = r#"id = "catalonia"
kind = "movement"
host = ["Spain"]

[name]
official = "Catalonia"

[[host_share]]
host = "Spain"
population = 16.4
area = 6.3
year = 2024
source = "https://s"

[[referendum]]
date = "2017-10-01"
question = "Independent & a republic?"
yes = 92.0
turnout = 43.0
recognized = false
source = "https://s"

[[referendum]]
date = "2014-11-09"
question = "A state?"
yes = 80.8
turnout = 37.0
recognized = false
source = "https://r?a=1&b=2"

[[conflict]]
start = "1640"
end = "1652"
side = ["Catalonia", "Spain"]
outcome = "reconquest"
source = "https://s"

[[conflict]]
start = "2017"
side = ["Generalitat", "Spain"]
outcome = "political"
source = "https://s"

[government]
name = "Generalitat"
since = "1977"
control = ["Barcelona", "Girona"]
source = "https://g"
"#;

const MOVEMENT_FIELD_LIST: [&str; 11] = [
	"host_typed",
	"host_population",
	"host_area",
	"host_share",
	"referendum",
	"conflict",
	"government",
	"host_share_source",
	"referendum_source",
	"conflict_source",
	"government_source",
];

const NEW_FIELD_LIST: [&str; 20] = [
	"area",
	"area_label",
	"world_rank_population",
	"world_rank_area",
	"alpha_2",
	"alpha_3",
	"tld",
	"ioc",
	"phone",
	"vehicle",
	"code_source",
	"currency",
	"currency_typed",
	"driving",
	"script",
	"script_typed",
	"demonym",
	"independence",
	"name_local",
	"area_source",
];

fn field_of(text: &str, name: &str) -> String {
	field_map("learn-geography", &parse_item(text).unwrap(), "")[name].clone()
}

#[test]
fn field_list_order_is_fixed() {
	let list = field_list();

	assert_eq!(
		list[..14],
		[
			"id",
			"kind",
			"name",
			"name_variant",
			"name_long",
			"badge",
			"recognition",
			"claim",
			"capital",
			"capital_list_typed",
			"population",
			"population_value",
			"population_label",
			"hook",
		]
	);
	assert_eq!(list[14], "picture_1");
	assert_eq!(list[19], "picture_6");
	assert_eq!(list[20], "picture_kind_1");
	assert_eq!(list[25], "picture_kind_6");
	assert_eq!(list[26], "caption_1");
	assert_eq!(list[31], "caption_6");
	assert_eq!(list[32], "population_source");
	assert_eq!(list[33], "recognition_source");
	assert_eq!(list[34], "name_former");
	assert_eq!(list[35], "name_accepted");
	assert_eq!(list.len(), 87);
}

#[test]
fn fields_hold_exactly_the_field_list() {
	let map = field_map("learn-geography", &parse_item(FRANCE).unwrap(), "");
	let mut expected = field_list();
	expected.sort_unstable();

	assert_eq!(map.keys().cloned().collect::<Vec<_>>(), expected);
}

#[test]
fn france_fields() {
	assert_eq!(field_of(FRANCE, "id"), "france");
	assert_eq!(field_of(FRANCE, "kind"), "country");
	assert_eq!(field_of(FRANCE, "name"), "France");
	assert_eq!(field_of(FRANCE, "name_long"), "French Republic");
	assert_eq!(field_of(FRANCE, "badge"), "UN member");
	assert_eq!(field_of(FRANCE, "capital"), "Paris");
	assert_eq!(field_of(FRANCE, "capital_list_typed"), "Paris");
	assert_eq!(field_of(FRANCE, "population_value"), "68373433");
	assert_eq!(field_of(FRANCE, "population"), "68,373,433");
	assert_eq!(field_of(FRANCE, "population_label"), "68.4 M (2025)");
}

#[test]
fn variant_is_newline_separated_for_the_judge() {
	assert_eq!(
		field_of(FRANCE, "name_variant"),
		"Republic of France\nLa France"
	);
}

#[test]
fn former_is_newline_separated_for_the_sheet() {
	assert_eq!(field_of(FRANCE, "name_former"), "Gaul");
	assert_eq!(field_of(KURDISTAN, "name_former"), "");
}

#[test]
fn accepted_joins_variant_then_former_for_the_judge() {
	assert_eq!(
		field_of(FRANCE, "name_accepted"),
		"Republic of France\nLa France\nGaul"
	);
	assert_eq!(field_of(KURDISTAN, "name_accepted"), "");
}

#[test]
fn picture_fields_per_slot() {
	assert_eq!(
		field_of(FRANCE, "picture_1"),
		"<img src=\"learn-geography-france-1.svg\">"
	);
	assert_eq!(field_of(FRANCE, "picture_kind_1"), "flag");
	assert_eq!(field_of(FRANCE, "caption_1"), "");
	assert_eq!(
		field_of(FRANCE, "picture_4"),
		"<img src=\"learn-geography-france-4.png\">"
	);
	assert_eq!(field_of(FRANCE, "picture_kind_4"), "map");
	assert_eq!(field_of(FRANCE, "caption_4"), "");
	assert_eq!(field_of(LANDMARK, "caption_3"), "Matterhorn");
}

#[test]
fn absent_picture_slot_is_empty() {
	for name in ["picture_2", "picture_kind_2", "caption_2", "description_2"] {
		assert_eq!(field_of(FRANCE, name), "", "{name}");
	}
}

#[test]
fn kurdistan_has_no_capital_field() {
	assert_eq!(field_of(KURDISTAN, "capital"), "");
	assert_eq!(field_of(KURDISTAN, "capital_list_typed"), "");
}

#[test]
fn kurdistan_is_a_movement_without_figures() {
	assert_eq!(
		field_of(KURDISTAN, "badge"),
		"movement: Turkey, Iraq, Iran, Syria"
	);
	for name in [
		"name_variant",
		"name_former",
		"name_accepted",
		"name_long",
		"recognition",
		"claim",
		"population",
		"population_value",
		"population_label",
		"hook",
	] {
		assert_eq!(field_of(KURDISTAN, name), "", "{name}");
	}
}

#[test]
fn multi_line_fields_use_line_breaks() {
	assert_eq!(field_of(SOUTH_AFRICA, "capital").matches("<br>").count(), 3);
	assert_eq!(field_of(WESTERN_SAHARA, "claim").matches("<br>").count(), 1);
	assert_eq!(field_of(KOSOVO, "recognition").matches("<br>").count(), 1);
}

#[test]
fn badge_follows_kind_and_status() {
	assert_eq!(field_of(WESTERN_SAHARA, "badge"), "territory of Morocco");
	assert_eq!(
		field_of(KOSOVO, "badge"),
		"recognized by 113/193 UN members"
	);
}

#[test]
fn source_fields_carry_the_url() {
	assert_eq!(
		field_of(FRANCE, "population_source"),
		"https://example.org/pop?a=1&amp;b=2"
	);
	assert_eq!(
		field_of(KOSOVO, "recognition_source"),
		"https://example.org/rec"
	);
}

#[test]
fn source_fields_are_empty_without_figure() {
	assert_eq!(field_of(KURDISTAN, "population_source"), "");
	assert_eq!(field_of(KURDISTAN, "recognition_source"), "");
	assert_eq!(field_of(FRANCE, "recognition_source"), "");
}

#[test]
fn hook_field_always_empty() {
	for text in [FRANCE, KURDISTAN, LANDMARK] {
		assert_eq!(field_of(text, "hook"), "");
	}
	assert!(field_list().contains(&"hook".to_owned()));
}

#[test]
fn description_field_per_slot() {
	assert_eq!(
		field_of(FRANCE, "description_1"),
		"Three &lt;vertical&gt; bands<br>of colour"
	);
	assert_eq!(
		field_of(LANDMARK, "description_3"),
		"Pyramid peak &amp; icon"
	);
	assert_eq!(field_of(LANDMARK, "description_1"), "");
}

#[test]
fn field_list_appends_description_after_name_accepted() {
	let list = field_list();

	assert_eq!(list[35], "name_accepted");
	for slot in 1..=6 {
		assert_eq!(list[35 + slot], format!("description_{slot}"));
	}
	assert_eq!(list.len(), 87);
}

#[test]
fn new_fields_appended_in_order() {
	let list = field_list();

	assert_eq!(list[41], "description_6");
	assert_eq!(list[42..62], NEW_FIELD_LIST);
}

#[test]
fn language_and_religion_fields_appended_after_profile() {
	assert_eq!(
		field_list()[62..68],
		[
			"language",
			"language_typed",
			"religion",
			"religion_typed",
			"language_source",
			"religion_source",
		]
	);
}

#[test]
fn france_language_and_religion_fields() {
	for (name, expected) in [
		(
			"language",
			"French 87.5% (2021) \u{b7} official\nBreton \u{b7} minority\nBasque \u{b7} minority\nArabic 4.0% (2021)\nEnglish \u{b7} second",
		),
		("language_typed", "French, Breton, Basque"),
		("language_source", "https://law\nhttps://census"),
		(
			"religion",
			"Unaffiliated 30.0% (2020)\nChristian 50.0% (2020)\nMuslim 8.5% (2020)",
		),
		("religion_typed", "Unaffiliated, Christian"),
		("religion_source", "https://pew"),
	] {
		assert_eq!(field_of(FRANCE, name), expected, "{name}");
	}
}

#[test]
fn kurdistan_has_no_language_or_religion_field() {
	for name in &field_list()[62..68] {
		assert_eq!(field_of(KURDISTAN, name), "", "{name}");
	}
}

#[test]
fn france_identity_and_figure_fields() {
	for (name, expected) in [
		("area", "551695"),
		("area_label", "551,695 km2 (2024)"),
		("area_source", "https://example.org/area?a=1&amp;b=2"),
		("world_rank_population", "23"),
		("world_rank_area", "49"),
		("alpha_2", "FR"),
		("alpha_3", "FRA"),
		("tld", ".fr"),
		("ioc", "FRA"),
		("phone", "+33"),
		("vehicle", "F"),
		("code_source", "https://www.wikidata.org/wiki/Q142"),
		("currency", "Euro (EUR, \u{20ac})\nCFP franc (XPF)"),
		("currency_typed", "Euro, CFP franc"),
		("driving", "right"),
		("script", "Latin"),
		("script_typed", "Latin"),
		("demonym", "French"),
		("independence", "1291 from Holy Roman Empire"),
		(
			"name_local",
			"R\u{e9}publique fran\u{e7}aise\nFrance &amp; Co",
		),
	] {
		assert_eq!(field_of(FRANCE, name), expected, "{name}");
	}
}

#[test]
fn script_is_one_per_line_and_typed_comma_separated() {
	assert_eq!(field_of(KURDISTAN, "script"), "Latin\nArabic");
	assert_eq!(field_of(KURDISTAN, "script_typed"), "Latin, Arabic");
}

#[test]
fn kurdistan_has_no_identity_or_figure_field() {
	for name in NEW_FIELD_LIST
		.into_iter()
		.filter(|name| !name.starts_with("script"))
	{
		assert_eq!(field_of(KURDISTAN, name), "", "{name}");
	}
}

#[test]
fn movement_fields_appended_last() {
	assert_eq!(field_list()[68..79], MOVEMENT_FIELD_LIST);
}

#[test]
fn catalonia_movement_fields() {
	for (name, expected) in [
		("host_typed", "Spain"),
		("host_population", "16"),
		("host_area", "6"),
		(
			"host_share",
			"Spain: 16.4% of population, 6.3% of area (2024)",
		),
		(
			"referendum",
			"2017-10-01: 92.0% yes, turnout 43.0%, not recognized by host\nIndependent &amp; a republic?\n2014-11-09: 80.8% yes, turnout 37.0%, not recognized by host\nA state?",
		),
		(
			"conflict",
			"1640 to 1652: Catalonia vs Spain, reconquest\nsince 2017, ongoing: Generalitat vs Spain, political",
		),
		(
			"government",
			"Generalitat since 1977\ncontrols Barcelona, Girona",
		),
		("host_share_source", "https://s"),
		("referendum_source", "https://s\nhttps://r?a=1&amp;b=2"),
		("conflict_source", "https://s"),
		("government_source", "https://g"),
	] {
		assert_eq!(field_of(CATALONIA, name), expected, "{name}");
	}
}

#[test]
fn kurdistan_hosts_typed_without_share() {
	assert_eq!(
		field_of(KURDISTAN, "host_typed"),
		"Turkey, Iraq, Iran, Syria"
	);
	for name in &MOVEMENT_FIELD_LIST[1..] {
		assert_eq!(field_of(KURDISTAN, name), "", "{name}");
	}
}

#[test]
fn france_has_no_movement_field() {
	for name in MOVEMENT_FIELD_LIST {
		assert_eq!(field_of(FRANCE, name), "", "{name}");
	}
}

#[test]
fn territory_host_not_typed() {
	for name in ["host_typed", "host_population", "host_area"] {
		assert_eq!(field_of(WESTERN_SAHARA, name), "", "{name}");
	}
	assert_eq!(
		field_of(WESTERN_SAHARA, "host_share"),
		"Morocco: 1.6% of population, 37.0% of area (2024)"
	);
}

#[test]
fn outline_field_set() {
	assert_eq!(
		field_of(FRANCE, "outline"),
		"<img src=\"learn-geography-france-outline.svg\">"
	);
	assert_eq!(field_of(KURDISTAN, "outline"), "");
	assert_eq!(field_list()[79], "outline");
}

#[test]
fn rank_field_precedes_cue_fields() {
	assert_eq!(field_list()[80], "rank");
}

#[test]
fn cue_fields_follow_rank() {
	let list = field_list();

	assert_eq!(list[81], "tld_cue");
	assert_eq!(list[82], "ioc_cue");
}

#[test]
fn capital_city_per_slot() {
	let list = field_list();

	assert_eq!(list[83], "capital_city_1");
	assert_eq!(list[84], "capital_city_2");
	assert_eq!(list[85], "capital_city_3");
	assert_eq!(list[86], "status_typed");
	assert_eq!(list.len(), 87);
	assert_eq!(field_of(SOUTH_AFRICA, "capital_city_1"), "Pretoria");
	assert_eq!(field_of(SOUTH_AFRICA, "capital_city_2"), "Cape Town");
	assert_eq!(field_of(SOUTH_AFRICA, "capital_city_3"), "Bloemfontein");
	assert_eq!(field_of(FRANCE, "capital_city_1"), "Paris");
	assert_eq!(field_of(FRANCE, "capital_city_2"), "");
	assert_eq!(field_of(FRANCE, "capital_city_3"), "");
}

#[test]
fn status_typed_lists_controller_then_claimants() {
	assert_eq!(
		field_of(WESTERN_SAHARA, "status_typed"),
		"Morocco, Polisario"
	);
	assert_eq!(field_of(FRANCE, "status_typed"), "");
}

#[test]
fn france_cue_fields_empty() {
	assert_eq!(field_of(FRANCE, "tld_cue"), "");
	assert_eq!(field_of(FRANCE, "ioc_cue"), "");
}

#[test]
fn rank_field_holds_the_fame_label() {
	let fame = "<span class=\"least\">3</span>";

	assert_eq!(
		field_map("learn-geography", &parse_item(FRANCE).unwrap(), fame)["rank"],
		fame
	);
}
