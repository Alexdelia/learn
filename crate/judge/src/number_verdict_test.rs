use crate::number_verdict::judge_number;
use crate::verdict::{Color, Verdict};

#[test]
fn within_fifteen_percent_is_green() {
	assert_eq!(
		judge_number("70 M", 68_400_000),
		Verdict::new(Color::Green, "off +2%")
	);
}

#[test]
fn under_shows_minus_sign() {
	assert_eq!(
		judge_number("60M", 68_400_000),
		Verdict::new(Color::Green, "off -12%")
	);
}

#[test]
fn exact_is_green_plus_zero() {
	assert_eq!(
		judge_number("68.4M", 68_400_000),
		Verdict::new(Color::Green, "off +0%")
	);
}

#[test]
fn tiny_negative_is_not_minus_zero() {
	assert_eq!(
		judge_number("68399999", 68_400_000),
		Verdict::new(Color::Green, "off +0%")
	);
}

#[test]
fn between_fifteen_and_thirty_is_orange() {
	assert_eq!(judge_number("85M", 68_400_000).color, Color::Orange);
	assert_eq!(judge_number("85M", 68_400_000).message, "off +24%");
}

#[test]
fn above_thirty_is_red() {
	assert_eq!(judge_number("100M", 63_000_000).color, Color::Red);
	assert_eq!(judge_number("100M", 63_000_000).message, "off +59%");
}

#[test]
fn boundaries_are_inclusive() {
	assert_eq!(judge_number("115", 100).color, Color::Green);
	assert_eq!(judge_number("85", 100).color, Color::Green);
	assert_eq!(judge_number("130", 100).color, Color::Orange);
	assert_eq!(judge_number("131", 100).color, Color::Red);
}

#[test]
fn rounding_applies_before_thresholds() {
	assert_eq!(
		judge_number("1154", 1000),
		Verdict::new(Color::Green, "off +15%")
	);
	assert_eq!(
		judge_number("1304", 1000),
		Verdict::new(Color::Orange, "off +30%")
	);
}

#[test]
fn half_rounds_away_from_zero() {
	assert_eq!(
		judge_number("1005", 1000),
		Verdict::new(Color::Green, "off +1%")
	);
	assert_eq!(
		judge_number("995", 1000),
		Verdict::new(Color::Green, "off -1%")
	);
}

#[test]
fn unknown_unit_is_unreadable() {
	assert_eq!(
		judge_number("68 millions", 1),
		Verdict::new(Color::Red, "unreadable")
	);
	assert_eq!(
		judge_number("abc", 1),
		Verdict::new(Color::Red, "unreadable")
	);
	assert_eq!(
		judge_number("1.5", 1),
		Verdict::new(Color::Red, "unreadable")
	);
}

#[test]
fn empty_is_no_answer() {
	assert_eq!(judge_number("  ", 1), Verdict::new(Color::Red, "no answer"));
}

#[test]
fn zero_real_is_unreadable() {
	assert_eq!(judge_number("5", 0), Verdict::new(Color::Red, "unreadable"));
	assert_eq!(judge_number("0", 0), Verdict::new(Color::Red, "unreadable"));
}

#[test]
fn extreme_values_do_not_panic() {
	assert_eq!(judge_number("18446744073709551615", 1).color, Color::Red);
	assert_eq!(judge_number("1", u64::MAX).message, "off -100%");
}
