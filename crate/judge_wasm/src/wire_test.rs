use judge::{Feedback, Item, Mark, Piece, PieceKind, Scale, Tick};

use crate::wire::encode;

fn piece(kind: PieceKind, text: &str) -> Piece {
	Piece {
		kind,
		text: String::from(text),
	}
}

fn item(mark: Mark, piece_list: Vec<Piece>, right: Option<&str>) -> Item {
	Item {
		mark,
		piece_list,
		right: right.map(String::from),
	}
}

fn feedback(item_list: Vec<Item>) -> Feedback {
	Feedback {
		item_list,
		note: None,
		scale: None,
	}
}

#[test]
fn right_name_is_one_item_one_piece() {
	let right = feedback(vec![Item::typed(Mark::Right, "Spain")]);

	assert_eq!(encode(&right), "item\tright\t\npiece\tsame\tSpain");
}

#[test]
fn close_item_lists_its_pieces() {
	let close = feedback(vec![item(
		Mark::Close,
		vec![
			piece(PieceKind::Same, "Tur"),
			piece(PieceKind::Removed, "y"),
			piece(PieceKind::Added, "ki"),
		],
		Some("Turkiye"),
	)]);

	assert_eq!(
		encode(&close),
		"item\tclose\tTurkiye\npiece\tsame\tTur\npiece\tremoved\ty\npiece\tadded\tki"
	);
}

#[test]
fn note_and_scale_and_ticks_encoded() {
	let scaled = Feedback {
		item_list: vec![Item::typed(Mark::Variant, "70M")],
		note: Some(String::from("off +2%")),
		scale: Some(Scale {
			close_limit: 5,
			gap: 2,
			label: String::from("+2%"),
			range: 100,
			tick_list: vec![
				Tick {
					label: String::from("-100%"),
					value: -100,
				},
				Tick {
					label: String::from("0"),
					value: 0,
				},
			],
			wrong_limit: 20,
		}),
	};

	assert_eq!(
		encode(&scaled),
		"item\tvariant\t\npiece\tsame\t70M\nnote\toff +2%\nscale\t2\t+2%\t5\t20\t100\ntick\t-100\t-100%\ntick\t0\t0"
	);
}

#[test]
fn escapes_backslash_tab_newline() {
	let odd = Feedback {
		item_list: vec![item(
			Mark::Wrong,
			vec![piece(PieceKind::Same, "a\\b\tc\nd")],
			Some("r\tight"),
		)],
		note: Some(String::from("n\note")),
		scale: Some(Scale {
			close_limit: 1,
			gap: 0,
			label: String::from("l\tabel"),
			range: 2,
			tick_list: vec![Tick {
				label: String::from("t\\"),
				value: 1,
			}],
			wrong_limit: 3,
		}),
	};

	assert_eq!(
		encode(&odd),
		"item\twrong\tr\\tight\npiece\tsame\ta\\\\b\\tc\\nd\nnote\tn\\note\nscale\t0\tl\\tabel\t1\t3\t2\ntick\t1\tt\\\\"
	);
}

#[test]
fn wrong_and_missing_marks_are_worded() {
	let two = feedback(vec![Item::struck("peru", None), Item::missing("Spain")]);

	assert_eq!(
		encode(&two),
		"item\twrong\t\npiece\tremoved\tperu\nitem\tmissing\t\npiece\tsame\tSpain"
	);
}
