use crate::piece::{Piece, PieceKind};
use crate::shown_text::shown_text;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
	Close,
	Missing,
	Right,
	Variant,
	Wrong,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Item {
	pub mark: Mark,
	pub piece_list: Vec<Piece>,
	pub right: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tick {
	pub label: String,
	pub value: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scale {
	pub close_limit: u8,
	pub gap: i64,
	pub label: String,
	pub range: u8,
	pub tick_list: Vec<Tick>,
	pub wrong_limit: u8,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Feedback {
	pub item_list: Vec<Item>,
	pub note: Option<String>,
	pub scale: Option<Scale>,
}

impl Item {
	#[must_use]
	pub fn missing(text: &str) -> Self {
		Self::typed(Mark::Missing, text)
	}

	#[must_use]
	pub fn struck(text: &str, right: Option<&str>) -> Self {
		Self {
			mark: Mark::Wrong,
			piece_list: one_piece(PieceKind::Removed, text),
			right: right.map(String::from),
		}
	}

	#[must_use]
	pub fn typed(mark: Mark, text: &str) -> Self {
		Self {
			mark,
			piece_list: one_piece(PieceKind::Same, text),
			right: None,
		}
	}
}

impl Feedback {
	#[must_use]
	pub fn item(item: Item) -> Self {
		Self {
			item_list: vec![item],
			note: None,
			scale: None,
		}
	}

	#[must_use]
	pub fn no_answer(expected_list: &[&str]) -> Self {
		Self {
			item_list: expected_list
				.iter()
				.map(|text| Item::missing(text))
				.collect(),
			note: Some(String::from("no answer")),
			scale: None,
		}
	}

	#[must_use]
	pub fn unreadable(typed: &str) -> Self {
		Self::item(Item::struck(&shown_text(typed), None)).with_note("unreadable")
	}

	#[must_use]
	pub fn with_note(self, note: &str) -> Self {
		Self {
			note: Some(String::from(note)),
			..self
		}
	}
}

fn one_piece(kind: PieceKind, text: &str) -> Vec<Piece> {
	vec![Piece {
		kind,
		text: String::from(text),
	}]
}
