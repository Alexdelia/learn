use item::Kind;

use crate::order::{OrderEntry, fnv1a, positions};

fn name_list() -> Vec<String> {
	(0..8).map(|index| format!("item{index}")).collect()
}

fn entry_list(name_list: &[String]) -> Vec<OrderEntry<'_>> {
	name_list
		.iter()
		.enumerate()
		.map(|(index, id)| OrderEntry {
			id,
			kind: Kind::Element,
			rank: u16::try_from(index.saturating_add(1)).ok(),
			total: 8,
		})
		.collect()
}

fn quartile_of(id: &str) -> usize {
	id.trim_start_matches("item")
		.parse::<usize>()
		.unwrap()
		.saturating_div(2)
}

#[test]
fn fnv1a_of_empty_is_offset_basis() {
	assert_eq!(fnv1a(""), 0xcbf2_9ce4_8422_2325);
}

#[test]
fn fnv1a_of_a_is_known_value() {
	assert_eq!(fnv1a("a"), 0xaf63_dc4c_8601_ec8c);
}

#[test]
fn first_four_span_four_quartiles() {
	let name_list = name_list();
	let position = positions(&entry_list(&name_list));

	let mut first_four: Vec<(&String, &u32)> = position.iter().collect();
	first_four.sort_by_key(|entry| *entry.1);
	let mut quartile_list: Vec<usize> = first_four
		.iter()
		.take(4)
		.map(|entry| quartile_of(entry.0))
		.collect();
	quartile_list.sort_unstable();

	assert_eq!(quartile_list, [0, 1, 2, 3]);
	let mut all: Vec<u32> = position.values().copied().collect();
	all.sort_unstable();
	assert_eq!(all, (0..8).collect::<Vec<u32>>());
}

#[test]
fn stable_across_calls() {
	let name_list = name_list();
	let entry = entry_list(&name_list);
	let mut reversed = entry.clone();
	reversed.reverse();

	assert_eq!(positions(&entry), positions(&entry));
	assert_eq!(positions(&entry), positions(&reversed));
}

#[test]
fn first_four_span_four_quartiles_at_total_nine() {
	let mut name_list = name_list();
	name_list.push("item8".to_owned());
	let with_new: Vec<OrderEntry<'_>> = name_list
		.iter()
		.enumerate()
		.map(|(index, id)| OrderEntry {
			id,
			kind: Kind::Element,
			rank: u16::try_from(index.saturating_add(1)).ok(),
			total: 9,
		})
		.collect();

	let position = positions(&with_new);

	let mut ordered: Vec<(&String, &u32)> = position.iter().collect();
	ordered.sort_by_key(|entry| *entry.1);
	let mut first_four: Vec<usize> = ordered
		.iter()
		.take(4)
		.map(|entry| {
			let index = entry.0.trim_start_matches("item").parse::<usize>().unwrap();
			index.saturating_mul(4).saturating_div(9)
		})
		.collect();
	first_four.sort_unstable();
	assert_eq!(first_four, [0, 1, 2, 3]);
}

#[test]
fn unranked_is_last_quartile() {
	let mut entry = entry_list_with_rank(4, "d");
	entry.truncate(3);
	entry.push(OrderEntry {
		id: "d",
		kind: Kind::Element,
		rank: None,
		total: 4,
	});

	assert_eq!(positions(&entry), positions(&entry_list_with_rank(4, "d")));
}

fn entry_list_with_rank<'entry>(rank: u16, id: &'entry str) -> Vec<OrderEntry<'entry>> {
	let other_list = [("a", 1_u16), ("b", 2), ("c", 3)];
	let mut list: Vec<OrderEntry<'entry>> = other_list
		.iter()
		.map(|&(name, other)| OrderEntry {
			id: name,
			kind: Kind::Element,
			rank: Some(other),
			total: 4,
		})
		.collect();
	list.push(OrderEntry {
		id,
		kind: Kind::Element,
		rank: Some(rank),
		total: 4,
	});
	list
}

fn entry(id: &str, kind: Kind, rank: u16, total: u16) -> OrderEntry<'_> {
	OrderEntry {
		id,
		kind,
		rank: Some(rank),
		total,
	}
}

#[test]
fn kinds_keep_their_own_quartiles() {
	let entry_list = [
		entry("gold", Kind::Element, 1, 2),
		entry("bronze", Kind::Alloy, 1, 1),
		entry("zinc", Kind::Element, 2, 2),
	];

	let position = positions(&entry_list);

	assert_eq!(position["gold"], 0);
	assert_eq!(position["bronze"], 1);
	assert_eq!(position["zinc"], 2);
}

#[test]
fn zero_total_is_last_quartile() {
	let entry_list = [
		entry("gold", Kind::Element, 1, 0),
		entry("iron", Kind::Element, 2, 4),
	];

	let position = positions(&entry_list);

	assert_eq!(position["iron"], 0);
	assert_eq!(position["gold"], 1);
}

#[test]
fn rank_above_total_is_last_quartile() {
	let entry_list = [
		entry("lead", Kind::Element, 9, 4),
		entry("iron", Kind::Element, 4, 4),
		entry("tin", Kind::Element, 3, 4),
	];

	let position = positions(&entry_list);

	assert_eq!(position["tin"], 0);
	assert_eq!(position["lead"], 1);
	assert_eq!(position["iron"], 2);
}

#[test]
fn hash_order_not_id_order_inside_a_quartile() {
	let entry_list = ["a", "b", "c", "d"].map(|id| OrderEntry {
		id,
		kind: Kind::Element,
		rank: None,
		total: 4,
	});

	let position = positions(&entry_list);

	assert_eq!(
		[position["d"], position["a"], position["c"], position["b"]],
		[0, 1, 2, 3]
	);
}
