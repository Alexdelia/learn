extern crate alloc;

use alloc::collections::BTreeMap;

use item::Kind;

const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0100_0000_01b3;
const LAST_QUARTILE: u32 = 3;
const QUARTILE_COUNT: u32 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct OrderEntry<'entry> {
	pub id: &'entry str,
	pub kind: Kind,
	pub rank: Option<u16>,
	pub total: u16,
}

pub(crate) fn fnv1a(text: &str) -> u64 {
	text.bytes().fold(OFFSET_BASIS, |hash, byte| {
		(hash ^ u64::from(byte)).wrapping_mul(PRIME)
	})
}

pub(crate) fn positions(entry_list: &[OrderEntry<'_>]) -> BTreeMap<String, u32> {
	let mut group_count: BTreeMap<(Kind, u32), u32> = BTreeMap::new();
	let mut slot_list: Vec<(u32, u32, Kind, u64, &str)> = Vec::new();
	let mut sorted = entry_list.to_vec();
	sorted.sort_by_key(|entry| (entry.kind, quartile(entry), fnv1a(entry.id), entry.id));
	for entry in &sorted {
		let quartile = quartile(entry);
		let count = group_count.entry((entry.kind, quartile)).or_default();
		slot_list.push((*count, quartile, entry.kind, fnv1a(entry.id), entry.id));
		*count = count.saturating_add(1);
	}
	slot_list.sort_unstable();
	slot_list
		.into_iter()
		.enumerate()
		.map(|(index, slot)| (slot.4.to_owned(), u32::try_from(index).unwrap_or(u32::MAX)))
		.collect()
}

fn quartile(entry: &OrderEntry<'_>) -> u32 {
	entry.rank.map_or(LAST_QUARTILE, |rank| {
		u32::from(rank)
			.saturating_sub(1)
			.saturating_mul(QUARTILE_COUNT)
			.checked_div(u32::from(entry.total))
			.map_or(LAST_QUARTILE, |found| found.min(LAST_QUARTILE))
	})
}
