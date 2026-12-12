use crate::feedback::{Feedback, Item, Mark};
use crate::name_feedback::name_feedback;
use crate::piece::{Piece, PieceKind};

fn piece(kind: PieceKind, text: &str) -> Piece {
	Piece {
		kind,
		text: text.to_owned(),
	}
}

fn close(piece_list: Vec<Piece>) -> Feedback {
	Feedback::item(Item {
		mark: Mark::Close,
		piece_list,
		right: None,
	})
}

#[test]
fn official_is_right() {
	assert_eq!(
		name_feedback("France", "France", &[]),
		Feedback::item(Item::typed(Mark::Right, "France"))
	);
}

#[test]
fn official_without_accent_keeps_typed_form() {
	assert_eq!(
		name_feedback("turkiye", "T\u{fc}rkiye", &[]),
		Feedback::item(Item::typed(Mark::Right, "turkiye"))
	);
}

#[test]
fn official_is_trimmed() {
	assert_eq!(
		name_feedback("  France ,", "France", &[]),
		Feedback::item(Item::typed(Mark::Right, "France"))
	);
}

#[test]
fn typo_is_close_with_added_letter() {
	assert_eq!(
		name_feedback("Swizerland", "Switzerland", &[]),
		close(vec![
			piece(PieceKind::Same, "Swi"),
			piece(PieceKind::Added, "t"),
			piece(PieceKind::Same, "zerland"),
		])
	);
}

#[test]
fn typo_is_close_with_removed_and_added_letters() {
	assert_eq!(
		name_feedback("Pors", "Paris", &[]),
		close(vec![
			piece(PieceKind::Same, "P"),
			piece(PieceKind::Removed, "o"),
			piece(PieceKind::Added, "a"),
			piece(PieceKind::Same, "r"),
			piece(PieceKind::Added, "i"),
			piece(PieceKind::Same, "s"),
		])
	);
}

#[test]
fn variant_has_official_note() {
	assert_eq!(
		name_feedback("Turkey", "T\u{fc}rkiye", &["Turkey"]),
		Feedback::item(Item::typed(Mark::Variant, "Turkey")).with_note("official: T\u{fc}rkiye")
	);
}

#[test]
fn far_is_struck_with_official() {
	assert_eq!(
		name_feedback("Austria", "Switzerland", &[]),
		Feedback::item(Item::struck("Austria", Some("Switzerland")))
	);
}

#[test]
fn empty_is_no_answer() {
	assert_eq!(
		name_feedback("", "Switzerland", &[]),
		Feedback::no_answer(&["Switzerland"])
	);
}
