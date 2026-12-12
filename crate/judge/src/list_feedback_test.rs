use crate::feedback::{Feedback, Item, Mark};
use crate::list_feedback::list_feedback;
use crate::piece::{Piece, PieceKind};

fn piece(kind: PieceKind, text: &str) -> Piece {
	Piece {
		kind,
		text: text.to_owned(),
	}
}

fn right(text: &str) -> Item {
	Item::typed(Mark::Right, text)
}

fn feedback(item_list: Vec<Item>) -> Feedback {
	Feedback {
		item_list,
		note: None,
		scale: None,
	}
}

#[test]
fn mixed_answer_shows_right_close_wrong_and_missing() {
	assert_eq!(
		list_feedback(
			"Pretoria, Cap Town, Johannesburg",
			&["Pretoria", "Cape Town", "Bloemfontein"]
		),
		feedback(vec![
			right("Pretoria"),
			Item {
				mark: Mark::Close,
				piece_list: vec![
					piece(PieceKind::Same, "Cap"),
					piece(PieceKind::Added, "e"),
					piece(PieceKind::Same, " Town"),
				],
				right: None,
			},
			Item::struck("Johannesburg", None),
			Item::missing("Bloemfontein"),
		])
	);
}

#[test]
fn typed_order_kept() {
	assert_eq!(
		list_feedback(
			"cape town, pretoria, bloemfontein",
			&["Pretoria", "Cape Town", "Bloemfontein"]
		),
		feedback(vec![
			right("cape town"),
			right("pretoria"),
			right("bloemfontein"),
		])
	);
}

#[test]
fn repeated_item_matches_once() {
	assert_eq!(
		list_feedback("Pretoria, Pretoria", &["Pretoria"]),
		feedback(vec![right("Pretoria"), Item::struck("Pretoria", None)])
	);
}

#[test]
fn exact_match_wins_over_typo_match() {
	assert_eq!(
		list_feedback("Pretorio, Pretoria", &["Pretoria", "Pretorio"]),
		feedback(vec![right("Pretorio"), right("Pretoria")])
	);
}

#[test]
fn empty_is_no_answer_with_every_missing() {
	assert_eq!(
		list_feedback("", &["Pretoria", "Cape Town", "Bloemfontein"]),
		Feedback::no_answer(&["Pretoria", "Cape Town", "Bloemfontein"])
	);
}

#[test]
fn empty_answer_lists_shown_expected_without_leading_space() {
	assert_eq!(
		list_feedback("", &["Pretoria", " Cape Town", " Bloemfontein "]),
		Feedback::no_answer(&["Pretoria", "Cape Town", "Bloemfontein"])
	);
}

#[test]
fn empty_answer_drops_empty_expected_item() {
	assert_eq!(
		list_feedback("", &["Pretoria", "", " , "]),
		Feedback::no_answer(&["Pretoria"])
	);
}

#[test]
fn empty_expected_with_answer_is_all_wrong() {
	assert_eq!(
		list_feedback("Paris", &[]),
		feedback(vec![Item::struck("Paris", None)])
	);
}

#[test]
fn noisy_accent_answer_is_right() {
	assert_eq!(
		list_feedback("  cote d'ivoire ,", &["C\u{f4}te d'Ivoire"]),
		feedback(vec![right("cote d'ivoire")])
	);
}

#[test]
fn empty_expected_item_is_dropped() {
	assert_eq!(
		list_feedback("Paris", &["Paris", " , "]),
		feedback(vec![right("Paris")])
	);
}
