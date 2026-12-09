extern crate alloc;

use alloc::collections::BTreeSet;
use core::cmp::Reverse;

pub(crate) fn largest_remainder(precise_list: &[u64], unit: u64) -> Vec<u64> {
	let total = precise_list.iter().copied().fold(0, u64::saturating_add);
	let target = total
		.saturating_add(unit.checked_div(2).unwrap_or_default())
		.checked_div(unit)
		.unwrap_or_default();
	let floor_list: Vec<u64> = precise_list
		.iter()
		.map(|precise| precise.checked_div(unit).unwrap_or_default())
		.collect();
	let deficit = target.saturating_sub(floor_list.iter().copied().fold(0, u64::saturating_add));
	let mut by_remainder: Vec<(usize, u64)> = precise_list
		.iter()
		.map(|precise| precise.checked_rem(unit).unwrap_or_default())
		.enumerate()
		.collect();
	by_remainder.sort_by_key(|&(_index, remainder)| Reverse(remainder));
	let bonus_set: BTreeSet<usize> = by_remainder
		.iter()
		.take(usize::try_from(deficit).unwrap_or_default())
		.map(|&(index, _remainder)| index)
		.collect();
	floor_list
		.iter()
		.enumerate()
		.map(|(index, floor)| floor.saturating_add(u64::from(bonus_set.contains(&index))))
		.collect()
}
