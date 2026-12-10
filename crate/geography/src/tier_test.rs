extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use subject::ItemView;

use crate::model::CARD_LIST;
use crate::order_file::CardKey;
use crate::tier::card_tier_map;

const FULL: [(&str, &str); 23] = [
	("picture_1", "<img>"),
	("picture_2", "<img>"),
	("capital_list_typed", "Paris"),
	("population_value", "68000000"),
	("outline", "<img>"),
	("picture_3", "<img>"),
	("picture_4", "<img>"),
	("picture_5", "<img>"),
	("picture_6", "<img>"),
	("alpha_2", "FR"),
	("tld_cue", ".tv"),
	("ioc_cue", "GER"),
	("script_typed", "Latin"),
	("capital_city_1", "Pretoria"),
	("capital_city_2", "Cape Town"),
	("capital_city_3", "Bloemfontein"),
	("language_typed", "French"),
	("religion_typed", "Christianity"),
	("currency_typed", "Euro"),
	("status_typed", "Morocco"),
	("host_typed", "Spain"),
	("host_population", "16"),
	("host_area", "6"),
];

const NEW_CARD_LIST: [(&str, &str, u8); 21] = [
	("name_map", "picture_2", 1),
	("outline_name", "outline", 1),
	("picture_name_3", "picture_3", 3),
	("picture_name_4", "picture_4", 3),
	("picture_name_5", "picture_5", 3),
	("picture_name_6", "picture_6", 3),
	("alpha_2", "alpha_2", 3),
	("alpha_2_name", "alpha_2", 3),
	("tld_name", "tld_cue", 3),
	("ioc_name", "ioc_cue", 3),
	("script", "script_typed", 3),
	("capital_name_1", "capital_city_1", 2),
	("capital_name_2", "capital_city_2", 2),
	("capital_name_3", "capital_city_3", 2),
	("language", "language_typed", 2),
	("religion", "religion_typed", 2),
	("currency", "currency_typed", 2),
	("status", "status_typed", 2),
	("host", "host_typed", 2),
	("host_population", "host_population", 2),
	("host_area", "host_area", 2),
];

fn view(id: &str, field_list: &[(&str, &str)]) -> ItemView {
	ItemView {
		field: field_list
			.iter()
			.map(|pair| (pair.0.to_owned(), pair.1.to_owned()))
			.collect(),
		id: id.to_owned(),
		media_list: Vec::new(),
		tag_list: Vec::new(),
		text: String::new(),
	}
}

fn key(id: &str, card: &str) -> CardKey {
	CardKey {
		id: id.to_owned(),
		card: card.to_owned(),
	}
}

#[test]
fn table_covers_card_list() {
	let view_list = [view("france", &FULL)];

	assert_eq!(
		card_tier_map(&view_list)
			.into_keys()
			.map(|key| key.card)
			.collect::<BTreeSet<_>>(),
		CARD_LIST.map(str::to_owned).into_iter().collect()
	);
}

#[test]
fn card_exists_when_its_guard_is_filled() {
	let view_list = [view("france", &FULL)];

	assert_eq!(
		card_tier_map(&view_list),
		BTreeMap::from([
			(key("france", "alpha_2"), 3),
			(key("france", "alpha_2_name"), 3),
			(key("france", "capital"), 2),
			(key("france", "capital_name_1"), 2),
			(key("france", "capital_name_2"), 2),
			(key("france", "capital_name_3"), 2),
			(key("france", "currency"), 2),
			(key("france", "flag_name"), 1),
			(key("france", "host"), 2),
			(key("france", "host_area"), 2),
			(key("france", "host_population"), 2),
			(key("france", "ioc_name"), 3),
			(key("france", "language"), 2),
			(key("france", "map_name"), 1),
			(key("france", "name_map"), 1),
			(key("france", "outline_name"), 1),
			(key("france", "picture_name_3"), 3),
			(key("france", "picture_name_4"), 3),
			(key("france", "picture_name_5"), 3),
			(key("france", "picture_name_6"), 3),
			(key("france", "population"), 2),
			(key("france", "religion"), 2),
			(key("france", "script"), 3),
			(key("france", "status"), 2),
			(key("france", "tld_name"), 3),
		])
	);
}

#[test]
fn filled_guard_gives_card_with_its_tier() {
	for (card, guard, tier) in NEW_CARD_LIST {
		let view_list = [view("france", &[(guard, "filled")])];

		assert_eq!(
			card_tier_map(&view_list).get(&key("france", card)).copied(),
			Some(tier),
			"{card}"
		);
	}
}

#[test]
fn empty_guard_skips_card() {
	for (card, guard, _) in NEW_CARD_LIST {
		let view_list = [view("france", &[(guard, "")])];

		assert_eq!(
			card_tier_map(&view_list).get(&key("france", card)),
			None,
			"{card}"
		);
	}
}

#[test]
fn empty_or_missing_guard_has_no_card() {
	let view_list = [view(
		"kurdistan",
		&[("picture_1", "<img>"), ("capital_list_typed", "")],
	)];

	assert_eq!(
		card_tier_map(&view_list),
		BTreeMap::from([(key("kurdistan", "flag_name"), 1)])
	);
}
