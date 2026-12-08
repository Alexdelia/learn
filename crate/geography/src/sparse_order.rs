extern crate alloc;

use alloc::collections::BTreeMap;

use crate::order_file::CardKey;

const STEP: u32 = 1024;

#[derive(Debug)]
pub(crate) struct SparseOrder {
	row_list: Vec<(CardKey, u32)>,
}

impl SparseOrder {
	fn gap_middle(&self, index: usize) -> Option<u32> {
		let lower = index
			.checked_sub(1)
			.and_then(|previous| self.row_list.get(previous))
			.map_or(0, |&(_, position)| position);
		let upper = match self.row_list.get(index) {
			Some(&(_, position)) => position,
			None => lower.checked_add(STEP.saturating_mul(2))?,
		};
		let half = upper
			.saturating_sub(lower)
			.checked_div(2)
			.unwrap_or_default();
		(half > 0).then_some(lower.saturating_add(half))
	}

	pub(crate) fn insert(&mut self, index: usize, key: CardKey) {
		let position = self.gap_middle(index).unwrap_or_else(|| {
			self.renumber();
			self.gap_middle(index).unwrap_or(u32::MAX)
		});
		self.row_list.insert(index, (key, position));
	}

	pub(crate) fn into_position_map(self) -> BTreeMap<CardKey, u32> {
		self.row_list.into_iter().collect()
	}

	pub(crate) fn key_list(&self) -> impl Iterator<Item = &CardKey> {
		self.row_list.iter().map(|row| &row.0)
	}

	pub(crate) const fn len(&self) -> usize {
		self.row_list.len()
	}

	pub(crate) fn new(position_map: BTreeMap<CardKey, u32>) -> Self {
		let mut row_list: Vec<(CardKey, u32)> = position_map.into_iter().collect();
		row_list.sort_by(|left, right| (left.1, &left.0).cmp(&(right.1, &right.0)));
		Self { row_list }
	}

	fn renumber(&mut self) {
		let mut position = 0_u32;
		for row in &mut self.row_list {
			position = position.saturating_add(STEP);
			row.1 = position;
		}
	}
}
