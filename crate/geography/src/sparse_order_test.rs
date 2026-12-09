extern crate alloc;

use alloc::collections::BTreeMap;

use crate::order_file::CardKey;
use crate::sparse_order::SparseOrder;

fn key(id: &str) -> CardKey {
	CardKey {
		id: id.to_owned(),
		card: "flag_name".to_owned(),
	}
}

fn sparse(pair_list: &[(&str, u32)]) -> SparseOrder {
	SparseOrder::new(pair_list.iter().map(|pair| (key(pair.0), pair.1)).collect())
}

#[test]
fn first_insert_gets_one_step() {
	let mut order = sparse(&[]);
	order.insert(0, key("a"));

	assert_eq!(
		order.into_position_map(),
		BTreeMap::from([(key("a"), 1024)])
	);
}

#[test]
fn tail_insert_adds_one_step() {
	let mut order = sparse(&[("a", 5)]);
	order.insert(1, key("b"));

	assert_eq!(
		order.into_position_map(),
		BTreeMap::from([(key("a"), 5), (key("b"), 1029)])
	);
}

#[test]
fn middle_insert_takes_gap_middle_without_moving_others() {
	let mut order = sparse(&[("a", 1024), ("c", 2048)]);
	order.insert(1, key("b"));

	assert_eq!(
		order.into_position_map(),
		BTreeMap::from([(key("a"), 1024), (key("b"), 1536), (key("c"), 2048)])
	);
}

#[test]
fn exhausted_gap_renumbers_keeping_order() {
	let mut order = sparse(&[("a", 1), ("c", 2)]);
	order.insert(1, key("b"));

	assert_eq!(
		order.into_position_map(),
		BTreeMap::from([(key("a"), 1024), (key("b"), 1536), (key("c"), 2048)])
	);
}

#[test]
fn tail_at_limit_renumbers() {
	let mut order = sparse(&[("a", u32::MAX)]);
	order.insert(1, key("b"));

	assert_eq!(
		order.into_position_map(),
		BTreeMap::from([(key("a"), 1024), (key("b"), 2048)])
	);
}

#[test]
fn key_list_follows_position() {
	let order = sparse(&[("b", 1), ("a", 2)]);

	assert_eq!(order.key_list().collect::<Vec<_>>(), [&key("b"), &key("a")]);
	assert_eq!(order.len(), 2);
}
