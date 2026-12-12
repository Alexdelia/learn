use crate::letter_diff::letter_diff;
use crate::piece::{Piece, PieceKind};

fn same(text: &str) -> Piece {
	Piece {
		kind: PieceKind::Same,
		text: text.to_owned(),
	}
}

fn added(text: &str) -> Piece {
	Piece {
		kind: PieceKind::Added,
		text: text.to_owned(),
	}
}

fn removed(text: &str) -> Piece {
	Piece {
		kind: PieceKind::Removed,
		text: text.to_owned(),
	}
}

#[test]
fn missing_letter_is_added() {
	assert_eq!(
		letter_diff("Swizerland", "Switzerland"),
		[same("Swi"), added("t"), same("zerland")]
	);
}

#[test]
fn typed_case_kept() {
	assert_eq!(
		letter_diff("swizerland", "Switzerland"),
		[same("swi"), added("t"), same("zerland")]
	);
}

#[test]
fn extra_letter_strikes_the_later_one() {
	assert_eq!(
		letter_diff("Phillippines", "Philippines"),
		[same("Phil"), removed("l"), same("ippines")]
	);
}

#[test]
fn substitution_then_addition() {
	assert_eq!(
		letter_diff("Pors", "Paris"),
		[
			same("P"),
			removed("o"),
			added("a"),
			same("r"),
			added("i"),
			same("s")
		]
	);
}

#[test]
fn swap_is_one_removed_then_one_added_run() {
	assert_eq!(
		letter_diff("Icelnad", "Iceland"),
		[same("Icel"), removed("na"), added("an"), same("d")]
	);
}

#[test]
fn space_inside_kept() {
	assert_eq!(
		letter_diff("Cap Town", "Cape Town"),
		[same("Cap"), added("e"), same(" Town")]
	);
}

#[test]
fn any_whitespace_matches_a_space() {
	assert_eq!(letter_diff("Cape\tTown", "Cape Town"), [same("Cape\tTown")]);
}

#[test]
fn empty_key_never_added() {
	assert_eq!(
		letter_diff("Hawai", "Hawai\u{2bb}i"),
		[same("Hawai"), added("i")]
	);
}

#[test]
fn empty_key_typed_shown_same() {
	assert_eq!(
		letter_diff("Hawai\u{2bb}i", "Hawaii"),
		[same("Hawai\u{2bb}i")]
	);
}

#[test]
fn empty_key_official_skipped_mid_text() {
	assert_eq!(letter_diff("Hawaii", "Hawai\u{2bb}i"), [same("Hawaii")]);
}

#[test]
fn empty_key_typed_after_edit_is_same() {
	assert_eq!(
		letter_diff("Ha\u{2bb}x", "Hawx"),
		[same("Ha\u{2bb}"), added("w"), same("x")]
	);
}

#[test]
fn accent_typed_matches() {
	assert_eq!(letter_diff("Turkiye", "T\u{fc}rkiye"), [same("Turkiye")]);
}

#[test]
fn multi_letter_fold_is_one_unit() {
	assert_eq!(
		letter_diff("Stra\u{df}e", "Strasse"),
		[same("Stra"), removed("\u{df}"), added("ss"), same("e")]
	);
	assert_eq!(
		letter_diff("Strasse", "Stra\u{df}e"),
		[same("Stra"), removed("ss"), added("\u{df}"), same("e")]
	);
	assert_eq!(
		letter_diff("Stra\u{df}e", "Stra\u{df}e"),
		[same("Stra\u{df}e")]
	);
}

#[test]
fn identical_is_one_same_piece() {
	assert_eq!(letter_diff("Paris", "Paris"), [same("Paris")]);
}

#[test]
fn empty_typed_is_all_added() {
	assert_eq!(letter_diff("", "Paris"), [added("Paris")]);
}

#[test]
fn empty_official_is_all_removed() {
	assert_eq!(letter_diff("Paris", ""), [removed("Paris")]);
}

#[test]
fn both_empty_is_no_piece() {
	assert_eq!(letter_diff("", ""), []);
}
