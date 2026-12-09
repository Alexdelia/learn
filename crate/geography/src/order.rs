extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use subject::ItemView;

use crate::order_file::{CardKey, OrderFile};
use crate::sparse_order::SparseOrder;
use crate::tier::card_tier_map;

const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;
const SEPARATOR: u8 = 0xff;
const SLOT_SALT: u32 = 32;

pub(crate) fn order(
	saved: &OrderFile,
	view_list: &[ItemView],
	host_map: &BTreeMap<String, Vec<String>>,
	seed: u64,
) -> OrderFile {
	let tier_map = card_tier_map(view_list);
	let mut sequence = SparseOrder::new(
		saved
			.position_map
			.iter()
			.filter(|&(key, _)| tier_map.contains_key(key))
			.map(|(key, position)| (key.clone(), *position))
			.collect(),
	);
	for (key, tier) in new_card_list(&tier_map, saved, host_map, seed) {
		let host_list = host_map.get(&key.id).map_or(&[][..], Vec::as_slice);
		let (start, end) = slot_range(&sequence, &key, tier, &tier_map, host_list);
		let slot_count = end.saturating_sub(start).saturating_add(1);
		let slot = pick(card_hash(seed, &key).rotate_left(SLOT_SALT), slot_count);
		sequence.insert(start.saturating_add(slot), key);
	}
	OrderFile {
		position_map: sequence.into_position_map(),
	}
}

fn new_card_list(
	tier_map: &BTreeMap<CardKey, u8>,
	saved: &OrderFile,
	host_map: &BTreeMap<String, Vec<String>>,
	seed: u64,
) -> Vec<(CardKey, u8)> {
	let depth_map = host_depth(host_map);
	let mut card_list: Vec<(CardKey, u8)> = tier_map
		.iter()
		.filter(|&(key, _)| !saved.position_map.contains_key(key))
		.map(|(key, tier)| (key.clone(), *tier))
		.collect();
	card_list.sort_by_cached_key(|card| {
		(
			depth_map.get(&card.0.id).copied().unwrap_or_default(),
			card.1,
			card_hash(seed, &card.0),
			card.0.clone(),
		)
	});
	card_list
}

fn slot_range(
	sequence: &SparseOrder,
	key: &CardKey,
	tier: u8,
	tier_map: &BTreeMap<CardKey, u8>,
	host_list: &[String],
) -> (usize, usize) {
	let mut seen_host: BTreeSet<&str> = BTreeSet::new();
	let mut tier_start = 0;
	let mut host_start = 0;
	let mut higher_tier_index = None;
	for (index, placed) in sequence.key_list().enumerate() {
		let placed_tier = tier_map.get(placed).filter(|_| placed.id == key.id);
		if placed_tier.is_some_and(|found| *found < tier) {
			tier_start = index.saturating_add(1);
		}
		if placed_tier.is_some_and(|found| *found > tier) {
			higher_tier_index = higher_tier_index.or(Some(index));
		}
		if host_list.contains(&placed.id) && seen_host.insert(placed.id.as_str()) {
			host_start = index.saturating_add(1);
		}
	}
	let end = higher_tier_index.unwrap_or(sequence.len()).max(tier_start);
	let start = if host_start <= end {
		tier_start.max(host_start)
	} else {
		tier_start
	};
	(start, end)
}

fn card_hash(seed: u64, key: &CardKey) -> u64 {
	fnv1a(seed, &[&key.id, &key.card])
}

fn pick(hash: u64, count: usize) -> usize {
	let remainder = hash
		.checked_rem(u64::try_from(count).unwrap_or(u64::MAX))
		.unwrap_or_default();
	usize::try_from(remainder).unwrap_or_default()
}

fn fnv1a(seed: u64, part_list: &[&str]) -> u64 {
	let byte_list = seed.to_le_bytes().into_iter().chain(
		part_list
			.iter()
			.flat_map(|part| part.bytes().chain([SEPARATOR])),
	);
	byte_list.fold(OFFSET_BASIS, |hash, byte| {
		(hash ^ u64::from(byte)).wrapping_mul(PRIME)
	})
}

fn host_depth(host_map: &BTreeMap<String, Vec<String>>) -> BTreeMap<String, usize> {
	let mut depth_map: BTreeMap<String, usize> =
		host_map.keys().map(|id| (id.clone(), 0)).collect();
	for _round in 0..host_map.len() {
		depth_map = host_map
			.iter()
			.map(|(id, host_list)| (id.clone(), deeper_than_host(&depth_map, host_list)))
			.collect();
	}
	depth_map
}

fn deeper_than_host(depth_map: &BTreeMap<String, usize>, host_list: &[String]) -> usize {
	host_list
		.iter()
		.map(|host| {
			depth_map
				.get(host)
				.copied()
				.unwrap_or_default()
				.saturating_add(1)
		})
		.max()
		.unwrap_or_default()
}
