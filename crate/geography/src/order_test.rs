extern crate alloc;

use alloc::collections::BTreeMap;

use subject::ItemView;

use crate::order::order;
use crate::order_file::{CardKey, OrderFile};

const SEED: u64 = 42;
const SEED_COUNT: u64 = 64;
const FULL: [&str; 6] = [
	"picture_1",
	"picture_2",
	"capital_list_typed",
	"population_value",
	"capital_city_1",
	"language_typed",
];
const TIER_1: [&str; 2] = ["flag_name", "map_name"];
const TIER_2: [&str; 4] = ["capital", "population", "capital_name_1", "language"];

fn view(id: &str, guard_list: &[&str]) -> ItemView {
	ItemView {
		field: guard_list
			.iter()
			.map(|guard| ((*guard).to_owned(), "x".to_owned()))
			.collect(),
		id: id.to_owned(),
		media_list: Vec::new(),
		tag_list: Vec::new(),
		text: String::new(),
	}
}

fn kurdistan() -> ItemView {
	view("kurdistan", &["picture_1", "picture_2", "population_value"])
}

fn base_view_list() -> Vec<ItemView> {
	vec![
		view("france", &FULL),
		view("switzerland", &FULL),
		view("denmark", &FULL),
		view("greenland", &FULL),
		view("morocco", &FULL),
		view("western_sahara", &FULL),
		kurdistan(),
	]
}

fn host_map(pair_list: &[(&str, &str)]) -> BTreeMap<String, Vec<String>> {
	pair_list
		.iter()
		.map(|pair| (pair.0.to_owned(), vec![pair.1.to_owned()]))
		.collect()
}

fn base_host_map() -> BTreeMap<String, Vec<String>> {
	host_map(&[("greenland", "denmark"), ("western_sahara", "morocco")])
}

fn position_list(file: &OrderFile, id: &str, card_list: &[&str]) -> Vec<u32> {
	file.position_map
		.iter()
		.filter(|pair| pair.0.id == id && card_list.contains(&pair.0.card.as_str()))
		.map(|(_, position)| *position)
		.collect()
}

fn first(file: &OrderFile, id: &str) -> u32 {
	file.position_map
		.iter()
		.filter(|pair| pair.0.id == id)
		.map(|(_, position)| *position)
		.min()
		.unwrap()
}

fn saved_file(row_list: &[(&str, &str, u32)]) -> OrderFile {
	OrderFile {
		position_map: row_list
			.iter()
			.map(|row| {
				let key = CardKey {
					id: row.0.to_owned(),
					card: row.1.to_owned(),
				};
				(key, row.2)
			})
			.collect(),
	}
}

fn fresh() -> OrderFile {
	order(
		&OrderFile::default(),
		&base_view_list(),
		&base_host_map(),
		SEED,
	)
}

#[test]
fn stable_for_saved_rows() {
	let saved = fresh();

	assert_eq!(
		order(&saved, &base_view_list(), &base_host_map(), SEED),
		saved
	);
}

#[test]
fn lower_tier_first_within_entry() {
	let file = fresh();

	for view in base_view_list() {
		let tier_1 = position_list(&file, &view.id, &TIER_1);
		let tier_2 = position_list(&file, &view.id, &TIER_2);
		assert!(
			tier_2.iter().min() > tier_1.iter().max(),
			"{}: {tier_1:?} {tier_2:?}",
			view.id
		);
	}
}

fn seed_list() -> impl Iterator<Item = u64> {
	0..SEED_COUNT
}

#[test]
fn outline_after_map_within_entry() {
	let view_list = [view("france", &["picture_1", "picture_2", "outline"])];

	for seed in seed_list() {
		let file = order_for(&view_list, &[], seed);
		let map_last = position_list(&file, "france", &["map_name", "name_map"])
			.into_iter()
			.max();
		let outline = position_list(&file, "france", &["outline_name"])
			.into_iter()
			.min();
		assert!(outline > map_last, "seed {seed}: {outline:?} {map_last:?}");
	}
}

fn order_for(view_list: &[ItemView], pair_list: &[(&str, &str)], seed: u64) -> OrderFile {
	order(&OrderFile::default(), view_list, &host_map(pair_list), seed)
}

fn after(file: &OrderFile, dependent: &str, host: &str) -> bool {
	first(file, dependent) > first(file, host)
}

#[test]
fn territory_after_host() {
	let pair_list = [("greenland", "denmark"), ("western_sahara", "morocco")];

	for (dependent, host) in pair_list {
		assert!(
			seed_list().any(|seed| !after(
				&order_for(&base_view_list(), &[], seed),
				dependent,
				host
			)),
			"{dependent} never before {host} without host rule"
		);
		assert!(
			seed_list().all(|seed| after(
				&order_for(&base_view_list(), &pair_list, seed),
				dependent,
				host
			)),
			"{dependent} before {host}"
		);
	}
}

#[test]
fn host_chain_respected() {
	let view_list = [view("a", &FULL), view("b", &FULL), view("c", &FULL)];
	let pair_list = [("c", "b"), ("b", "a")];

	for (dependent, host) in pair_list {
		assert!(seed_list().any(|seed| !after(&order_for(&view_list, &[], seed), dependent, host)));
	}
	assert!(seed_list().all(|seed| {
		let file = order_for(&view_list, &pair_list, seed);
		after(&file, "c", "b") && after(&file, "b", "a")
	}));
}

#[test]
fn host_cycle_still_orders_every_card() {
	let view_list = [view("a", &FULL), view("b", &FULL)];

	assert_eq!(
		order_for(&view_list, &[("a", "b"), ("b", "a")], SEED)
			.position_map
			.len(),
		14
	);
}

#[test]
fn new_lower_tier_card_before_saved_higher_tier() {
	let saved = saved_file(&[("x", "capital", 1024)]);

	for seed in seed_list() {
		let file = order(&saved, &[view("x", &FULL)], &BTreeMap::new(), seed);
		let capital = position_list(&file, "x", &["capital"]);
		assert_eq!(capital, [1024]);
		assert!(
			position_list(&file, "x", &TIER_1)
				.iter()
				.all(|found| *found < 1024)
		);
		let tier_1_last = position_list(&file, "x", &TIER_1).into_iter().max();
		assert!(
			position_list(&file, "x", &["population"])
				.into_iter()
				.all(|found| Some(found) > tier_1_last)
		);
	}
}

#[test]
fn tier_bound_wins_over_later_host() {
	let saved = saved_file(&[("x", "capital", 1024), ("h", "flag_name", 2048)]);
	let view_list = [view("x", &FULL), view("h", &["picture_1"])];

	for seed in seed_list() {
		let file = order(&saved, &view_list, &host_map(&[("x", "h")]), seed);
		assert!(
			position_list(&file, "x", &TIER_1)
				.iter()
				.all(|found| *found < 1024)
		);
	}
}

#[test]
fn host_bound_kept_below_saved_higher_tier() {
	let saved = saved_file(&[("h", "flag_name", 1024), ("x", "capital", 4096)]);
	let view_list = [view("x", &FULL), view("h", &["picture_1"])];

	for seed in seed_list() {
		let file = order(&saved, &view_list, &host_map(&[("x", "h")]), seed);
		assert!(
			position_list(&file, "x", &TIER_1)
				.iter()
				.all(|found| *found > 1024 && *found < 4096)
		);
	}
}

#[test]
fn missing_host_ignored() {
	let file = order(
		&OrderFile::default(),
		&[kurdistan()],
		&host_map(&[("kurdistan", "turkey")]),
		SEED,
	);

	assert_eq!(position_list(&file, "kurdistan", &TIER_1).len(), 2);
}

fn late_host_order(seed: u64, pair_list: &[(&str, &str)]) -> OrderFile {
	let view_list_before: Vec<ItemView> = base_view_list()
		.into_iter()
		.filter(|view| view.id != "kurdistan")
		.collect();
	let saved = order(
		&OrderFile::default(),
		&view_list_before,
		&base_host_map(),
		seed,
	);
	let mut view_list_after = base_view_list();
	view_list_after.push(view("turkey", &FULL));
	let mut host_map_after = base_host_map();
	host_map_after.extend(host_map(pair_list));
	order(&saved, &view_list_after, &host_map_after, seed)
}

#[test]
fn late_host_moves_unsaved_dependent() {
	assert!(seed_list().any(|seed| !after(&late_host_order(seed, &[]), "kurdistan", "turkey")));
	assert!(seed_list().all(|seed| after(
		&late_host_order(seed, &[("kurdistan", "turkey")]),
		"kurdistan",
		"turkey"
	)));
}

#[test]
fn saved_dependent_stays_when_host_arrives() {
	let saved = order(
		&OrderFile::default(),
		&[kurdistan()],
		&BTreeMap::new(),
		SEED,
	);

	let file = order(
		&saved,
		&[kurdistan(), view("turkey", &FULL)],
		&host_map(&[("kurdistan", "turkey")]),
		SEED,
	);

	assert_eq!(
		position_list(&file, "kurdistan", &["flag_name", "map_name", "population"]),
		position_list(
			&saved,
			"kurdistan",
			&["flag_name", "map_name", "population"]
		)
	);
}

#[test]
fn empty_card_not_ordered() {
	let file = fresh();

	assert_eq!(
		position_list(&file, "kurdistan", &["capital"]),
		Vec::<u32>::new()
	);
	assert_eq!(position_list(&file, "kurdistan", &["population"]).len(), 1);
}

#[test]
fn removed_card_row_dropped() {
	let saved = fresh();

	let file = order(&saved, &[kurdistan()], &BTreeMap::new(), SEED);

	assert_eq!(file.position_map.len(), 4);
}

#[test]
fn deterministic() {
	let mut reversed = base_view_list();
	reversed.reverse();

	assert_eq!(
		order(&OrderFile::default(), &reversed, &base_host_map(), SEED),
		fresh()
	);
}

#[test]
fn every_existing_card_ordered() {
	assert_eq!(fresh().position_map.len(), 46);
}
