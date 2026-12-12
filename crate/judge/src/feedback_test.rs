use crate::feedback::{Feedback, Item, Mark};
use crate::piece::{Piece, PieceKind};

fn piece(kind: PieceKind, text: &str) -> Piece {
	Piece {
		kind,
		text: text.to_owned(),
	}
}

#[test]
fn typed_item_is_one_same_piece_without_right() {
	assert_eq!(
		Item::typed(Mark::Right, "France"),
		Item {
			mark: Mark::Right,
			piece_list: vec![piece(PieceKind::Same, "France")],
			right: None,
		}
	);
}

#[test]
fn struck_item_is_one_removed_piece_with_right() {
	assert_eq!(
		Item::struck("Austria", Some("Switzerland")),
		Item {
			mark: Mark::Wrong,
			piece_list: vec![piece(PieceKind::Removed, "Austria")],
			right: Some(String::from("Switzerland")),
		}
	);
}

#[test]
fn struck_item_without_right() {
	assert_eq!(Item::struck("x", None).right, None);
}

#[test]
fn missing_item_is_one_same_piece() {
	assert_eq!(
		Item::missing("Switzerland"),
		Item {
			mark: Mark::Missing,
			piece_list: vec![piece(PieceKind::Same, "Switzerland")],
			right: None,
		}
	);
}

#[test]
fn no_answer_is_one_missing_item_each_with_note() {
	assert_eq!(
		Feedback::no_answer(&["a", "b"]),
		Feedback {
			item_list: vec![Item::missing("a"), Item::missing("b")],
			note: Some(String::from("no answer")),
			scale: None,
		}
	);
}

#[test]
fn unreadable_is_one_struck_shown_item_with_note() {
	assert_eq!(
		Feedback::unreadable("  ??  x ,"),
		Feedback {
			item_list: vec![Item::struck("?? x", None)],
			note: Some(String::from("unreadable")),
			scale: None,
		}
	);
}

#[test]
fn item_feedback_has_one_item_and_no_note() {
	assert_eq!(
		Feedback::item(Item::typed(Mark::Right, "a")),
		Feedback {
			item_list: vec![Item::typed(Mark::Right, "a")],
			note: None,
			scale: None,
		}
	);
}

#[test]
fn with_note_sets_note() {
	assert_eq!(
		Feedback::item(Item::typed(Mark::Variant, "Turkey"))
			.with_note("official: T\u{fc}rkiye")
			.note,
		Some(String::from("official: T\u{fc}rkiye"))
	);
}
