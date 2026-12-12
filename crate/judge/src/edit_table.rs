use crate::letter_unit::LetterUnit;

pub(crate) struct EditTable {
	row_list: Vec<Vec<usize>>,
}

impl EditTable {
	pub(crate) fn cost(&self, typed_index: usize, official_index: usize) -> usize {
		self.row_list
			.get(typed_index)
			.and_then(|row| row.get(official_index))
			.copied()
			.unwrap_or_default()
	}

	pub(crate) fn new(typed_list: &[LetterUnit], official_list: &[LetterUnit]) -> Self {
		let mut row_list = vec![row(None, official_list, &[])];
		for typed in typed_list.iter().rev() {
			let below_row = row_list.last().map_or_default(Vec::as_slice);
			let next = row(Some(typed), official_list, below_row);
			row_list.push(next);
		}
		row_list.reverse();
		Self { row_list }
	}
}

fn row(
	typed: Option<&LetterUnit>,
	official_list: &[LetterUnit],
	below_row: &[usize],
) -> Vec<usize> {
	let mut reversed = Vec::new();
	for index in (0..=official_list.len()).rev() {
		let next_index = index.saturating_add(1);
		let right = reversed.last().copied().unwrap_or_default();
		let below = below_row.get(index).copied().unwrap_or_default();
		let diagonal = below_row.get(next_index).copied().unwrap_or_default();
		reversed.push(cell(
			typed,
			official_list.get(index),
			diagonal,
			below,
			right,
		));
	}
	reversed.reverse();
	reversed
}

fn cell(
	typed: Option<&LetterUnit>,
	official: Option<&LetterUnit>,
	diagonal: usize,
	below: usize,
	right: usize,
) -> usize {
	match (typed, official) {
		(None, None) => 0,
		(Some(unit), _) if unit.is_skipped() => below,
		(_, Some(unit)) if unit.is_skipped() => right,
		(Some(typed_unit), Some(official_unit)) => diagonal
			.saturating_add(usize::from(!typed_unit.is_same_as(official_unit)))
			.min(below.saturating_add(1))
			.min(right.saturating_add(1)),
		(Some(_), None) => below.saturating_add(1),
		(None, Some(_)) => right.saturating_add(1),
	}
}
