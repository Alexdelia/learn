use crate::fold::fold_letter;

pub(crate) struct LetterUnit {
	key: String,
	letter: char,
}

impl LetterUnit {
	pub(crate) fn is_same_as(&self, other: &Self) -> bool {
		self.key == other.key
	}

	pub(crate) const fn is_skipped(&self) -> bool {
		self.key.is_empty()
	}

	pub(crate) const fn letter(&self) -> char {
		self.letter
	}
}

pub(crate) fn letter_unit_list(text: &str) -> Vec<LetterUnit> {
	text.chars()
		.map(|letter| LetterUnit {
			key: if letter.is_whitespace() {
				" ".to_owned()
			} else {
				fold_letter(letter)
			},
			letter,
		})
		.collect()
}
