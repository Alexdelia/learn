use crate::religion::Religion;
use crate::religion_group::ReligionGroup;
use crate::religion_text::{field_list, line_list, typed};
use crate::share::Share;

fn religion(group: ReligionGroup, tenth: u16, source: &str) -> Religion {
	Religion {
		group,
		share: Share::from_tenth(tenth),
		source: source.to_owned(),
		year: 2020,
	}
}

fn mixed() -> Vec<Religion> {
	vec![
		religion(ReligionGroup::Muslim, 80, "https://pew"),
		religion(ReligionGroup::Christian, 500, "https://pew"),
		religion(ReligionGroup::Unaffiliated, 400, "https://own?a=1&b=2"),
	]
}

#[test]
fn typed_keeps_fifteen_percent() {
	assert_eq!(typed(&mixed()), "Christian, Unaffiliated");
}

#[test]
fn typed_keeps_exactly_fifteen_percent() {
	let list = [
		religion(ReligionGroup::Hindu, 150, ""),
		religion(ReligionGroup::Buddhist, 149, ""),
	];

	assert_eq!(typed(&list), "Hindu");
}

#[test]
fn every_group_label() {
	let label_list: Vec<String> = [
		ReligionGroup::Christian,
		ReligionGroup::Muslim,
		ReligionGroup::Unaffiliated,
		ReligionGroup::Hindu,
		ReligionGroup::Buddhist,
		ReligionGroup::Jewish,
		ReligionGroup::Other,
	]
	.into_iter()
	.map(|group| group.to_string())
	.collect();

	assert_eq!(
		label_list,
		[
			"Christian",
			"Muslim",
			"Unaffiliated",
			"Hindu",
			"Buddhist",
			"Jewish",
			"Other religions",
		]
	);
}

#[test]
fn line_list_puts_typed_first_with_share() {
	assert_eq!(
		line_list(&mixed()),
		[
			"Christian 50.0% (2020)",
			"Unaffiliated 40.0% (2020)",
			"Muslim 8.0% (2020)",
		]
	);
}

#[test]
fn field_list_escapes_and_dedups_source() {
	assert_eq!(
		field_list(&mixed()),
		[
			(
				"religion",
				"Christian 50.0% (2020)\nUnaffiliated 40.0% (2020)\nMuslim 8.0% (2020)".to_owned()
			),
			("religion_typed", "Christian, Unaffiliated".to_owned()),
			(
				"religion_source",
				"https://pew\nhttps://own?a=1&amp;b=2".to_owned()
			),
		]
	);
}

#[test]
fn no_religion_gives_empty_field() {
	assert_eq!(
		field_list(&[]),
		[
			("religion", String::new()),
			("religion_typed", String::new()),
			("religion_source", String::new()),
		]
	);
}
