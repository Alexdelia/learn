use crate::feedback::{Feedback, Item, Mark, Scale, Tick};
use crate::number_feedback::number_feedback;

fn tick(value: i64, label: &str) -> Tick {
	Tick {
		label: label.to_owned(),
		value,
	}
}

fn scale(gap: i64, label: &str) -> Scale {
	Scale {
		close_limit: 15,
		gap,
		label: label.to_owned(),
		range: 45,
		tick_list: vec![
			tick(-30, "-30"),
			tick(-15, "-15"),
			tick(0, "0"),
			tick(15, "+15"),
			tick(30, "+30"),
		],
		wrong_limit: 30,
	}
}

fn readable(mark: Mark, text: &str, right: &str, gap: i64, label: &str) -> Feedback {
	Feedback {
		item_list: vec![Item {
			right: Some(right.to_owned()),
			..Item::typed(mark, text)
		}],
		note: None,
		scale: Some(scale(gap, label)),
	}
}

fn gap_and_mark(typed: &str, real: u64) -> (i64, Mark) {
	let feedback = number_feedback(typed, real);
	let found = feedback.scale.map_or_default(|scale| scale.gap);
	(found, feedback.item_list[0].mark)
}

#[test]
fn under_is_close_with_negative_gap() {
	assert_eq!(
		number_feedback("55M", 68_400_000),
		readable(Mark::Close, "55M", "68.4 M", -20, "-20%")
	);
}

#[test]
fn within_limit_is_right() {
	assert_eq!(
		number_feedback("60M", 68_400_000),
		readable(Mark::Right, "60M", "68.4 M", -12, "-12%")
	);
}

#[test]
fn exact_has_zero_label() {
	assert_eq!(
		number_feedback("68.4M", 68_400_000),
		readable(Mark::Right, "68.4M", "68.4 M", 0, "0%")
	);
}

#[test]
fn far_over_is_wrong_not_struck() {
	assert_eq!(
		number_feedback("100M", 63_000_000),
		readable(Mark::Wrong, "100M", "63.0 M", 59, "+59%")
	);
}

#[test]
fn unparsable_is_struck_with_right() {
	assert_eq!(
		number_feedback("abc", 68_400_000),
		Feedback::item(Item::struck("abc", Some("68.4 M"))).with_note("unreadable")
	);
}

#[test]
fn zero_real_is_unreadable_without_right() {
	assert_eq!(
		number_feedback("5", 0),
		Feedback::item(Item::struck("5", None)).with_note("unreadable")
	);
	assert_eq!(
		number_feedback("0", 0),
		Feedback::item(Item::struck("0", None)).with_note("unreadable")
	);
}

#[test]
fn empty_is_no_answer() {
	assert_eq!(
		number_feedback("  ", 68_400_000),
		Feedback::no_answer(&["68.4 M"])
	);
}

#[test]
fn tiny_negative_is_not_minus_zero() {
	assert_eq!(gap_and_mark("68399999", 68_400_000), (0, Mark::Right));
	assert_eq!(
		number_feedback("68399999", 68_400_000).scale.unwrap().label,
		"0%"
	);
}

#[test]
fn between_limits_is_close() {
	assert_eq!(gap_and_mark("85M", 68_400_000), (24, Mark::Close));
}

#[test]
fn boundaries_are_inclusive() {
	assert_eq!(gap_and_mark("115", 100), (15, Mark::Right));
	assert_eq!(gap_and_mark("85", 100), (-15, Mark::Right));
	assert_eq!(gap_and_mark("130", 100), (30, Mark::Close));
	assert_eq!(gap_and_mark("131", 100), (31, Mark::Wrong));
}

#[test]
fn rounding_applies_before_limits() {
	assert_eq!(gap_and_mark("1154", 1000), (15, Mark::Right));
	assert_eq!(gap_and_mark("1304", 1000), (30, Mark::Close));
}

#[test]
fn half_rounds_away_from_zero() {
	assert_eq!(gap_and_mark("1005", 1000), (1, Mark::Right));
	assert_eq!(gap_and_mark("995", 1000), (-1, Mark::Right));
}

#[test]
fn unknown_unit_is_unreadable() {
	for typed in ["68 millions", "abc", "1.5"] {
		assert_eq!(
			number_feedback(typed, 1),
			Feedback::item(Item::struck(typed, Some("1"))).with_note("unreadable")
		);
	}
}

#[test]
fn extreme_values_do_not_panic() {
	assert_eq!(
		gap_and_mark("18446744073709551615", 1),
		(i64::MAX, Mark::Wrong)
	);
	assert_eq!(gap_and_mark("1", u64::MAX), (-100, Mark::Wrong));
}
