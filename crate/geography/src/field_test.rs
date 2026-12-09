use crate::field::{field_list, field_map};
use crate::item::parse_item;

const FRANCE: &str = r#"id = "france"
kind = "country"
un = "member"
hook = "Wine & cheese\nand more"

[name]
official = "France"
long = "French Republic"
variant = ["Republic of France", "La France"]
former = ["Gaul"]

[[capital]]
city = "Paris"
role = "official"

[population]
value = 68373433
year = 2025
source = "https://example.org/pop?a=1&b=2"

[[picture]]
slot = 1
kind = "flag"
file = "picture-1.svg"
caption = "Flag <tricolour>"

[[picture]]
slot = 4
kind = "map"
file = "picture-4.png"
caption = "Map"
"#;

const KURDISTAN: &str = r#"id = "kurdistan"
kind = "movement"
host = ["Turkey", "Iraq", "Iran", "Syria"]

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

[name]
official = "Western Sahara"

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

fn field_of(text: &str, name: &str) -> String {
	field_map("learn-geography", &parse_item(text).unwrap())[name].clone()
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
	assert_eq!(list.len(), 36);
}

#[test]
fn fields_hold_exactly_the_field_list() {
	let map = field_map("learn-geography", &parse_item(FRANCE).unwrap());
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
	assert_eq!(field_of(FRANCE, "hook"), "Wine &amp; cheese<br>and more");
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
	assert_eq!(field_of(FRANCE, "caption_1"), "Flag &lt;tricolour&gt;");
	assert_eq!(
		field_of(FRANCE, "picture_4"),
		"<img src=\"learn-geography-france-4.png\">"
	);
	assert_eq!(field_of(FRANCE, "picture_kind_4"), "map");
	assert_eq!(field_of(FRANCE, "caption_4"), "Map");
}

#[test]
fn absent_picture_slot_is_empty() {
	for name in ["picture_2", "picture_kind_2", "caption_2"] {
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
