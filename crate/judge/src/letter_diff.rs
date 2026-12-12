use crate::edit_table::EditTable;
use crate::letter_unit::{LetterUnit, letter_unit_list};
use crate::piece::Piece;
use crate::piece_builder::PieceBuilder;

#[derive(Clone, Copy)]
enum Step {
	Add(char),
	Keep(char),
	KeepTyped(char),
	Remove(char),
	Replace { typed: char, official: char },
	Skip,
}

struct Walk {
	builder: PieceBuilder,
	official_index: usize,
	official_list: Vec<LetterUnit>,
	table: EditTable,
	typed_index: usize,
	typed_list: Vec<LetterUnit>,
}

impl Walk {
	fn apply(&mut self, step: Step) {
		match step {
			Step::Add(letter) => {
				self.builder.push_added(letter);
				self.official_index = self.official_index.saturating_add(1);
			}
			Step::Keep(letter) => {
				self.builder.push_same(letter);
				self.typed_index = self.typed_index.saturating_add(1);
				self.official_index = self.official_index.saturating_add(1);
			}
			Step::KeepTyped(letter) => {
				self.builder.push_same(letter);
				self.typed_index = self.typed_index.saturating_add(1);
			}
			Step::Remove(letter) => {
				self.builder.push_removed(letter);
				self.typed_index = self.typed_index.saturating_add(1);
			}
			Step::Replace { typed, official } => {
				self.builder.push_removed(typed);
				self.builder.push_added(official);
				self.typed_index = self.typed_index.saturating_add(1);
				self.official_index = self.official_index.saturating_add(1);
			}
			Step::Skip => self.official_index = self.official_index.saturating_add(1),
		}
	}

	fn cost_ahead(&self, typed_step: usize, official_step: usize) -> usize {
		self.table.cost(
			self.typed_index.saturating_add(typed_step),
			self.official_index.saturating_add(official_step),
		)
	}

	fn edit_step(&self, typed: &LetterUnit, official: &LetterUnit) -> Step {
		let cost = self.cost_ahead(0, 0);
		if typed.is_same_as(official) {
			Step::Keep(typed.letter())
		} else if cost == self.cost_ahead(1, 1).saturating_add(1) {
			Step::Replace {
				typed: typed.letter(),
				official: official.letter(),
			}
		} else if cost == self.cost_ahead(1, 0).saturating_add(1) {
			Step::Remove(typed.letter())
		} else {
			Step::Add(official.letter())
		}
	}

	fn next_step(&self) -> Option<Step> {
		let typed = self.typed_list.get(self.typed_index);
		let official = self.official_list.get(self.official_index);
		match (typed, official) {
			(None, None) => None,
			(Some(unit), _) if unit.is_skipped() => Some(Step::KeepTyped(unit.letter())),
			(_, Some(unit)) if unit.is_skipped() => Some(Step::Skip),
			(Some(typed_unit), Some(official_unit)) => {
				Some(self.edit_step(typed_unit, official_unit))
			}
			(Some(unit), None) => Some(Step::Remove(unit.letter())),
			(None, Some(unit)) => Some(Step::Add(unit.letter())),
		}
	}
}

#[must_use]
pub fn letter_diff(typed: &str, official: &str) -> Vec<Piece> {
	let typed_list = letter_unit_list(typed);
	let official_list = letter_unit_list(official);
	let mut walk = Walk {
		builder: PieceBuilder::default(),
		official_index: 0,
		table: EditTable::new(&typed_list, &official_list),
		typed_index: 0,
		official_list,
		typed_list,
	};
	while let Some(step) = walk.next_step() {
		walk.apply(step);
	}
	walk.builder.finish()
}
