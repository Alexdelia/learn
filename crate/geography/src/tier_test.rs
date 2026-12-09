extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use subject::ItemView;

use crate::model::CARD_LIST;
use crate::order_file::CardKey;
use crate::tier::card_tier_map;

const FULL: [(&str, &str); 4] = [
	("picture_1", "<img>"),
	("picture_2", "<img>"),
	("capital_list_typed", "Paris"),
	("population_value", "68000000"),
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
			(key("france", "capital"), 2),
			(key("france", "flag_name"), 1),
			(key("france", "map_name"), 1),
			(key("france", "population"), 2),
		])
	);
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
