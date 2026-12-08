use crate::list_verdict::judge_list;
use crate::verdict::{Color, Verdict};

const CAPITAL_LIST: [&str; 3] = ["Pretoria", "Cape Town", "Bloemfontein"];

#[test]
fn all_in_any_order_is_green() {
	assert_eq!(
		judge_list("cape town, pretoria, bloemfontein", &CAPITAL_LIST).color,
		Color::Green
	);
	assert_eq!(
		judge_list("cape town, pretoria, bloemfontein", &CAPITAL_LIST).message,
		""
	);
}

#[test]
fn some_is_orange_with_missing() {
	assert_eq!(
		judge_list("Pretoria", &CAPITAL_LIST),
		Verdict::new(Color::Orange, "missing: Cape Town, Bloemfontein")
	);
}

#[test]
fn noisy_accent_answer_is_green() {
	assert_eq!(
		judge_list("  cote d'ivoire ,", &["C\u{f4}te d'Ivoire"]).color,
		Color::Green
	);
}

#[test]
fn none_is_red_with_missing_and_wrong() {
	assert_eq!(
		judge_list("Johannesburg", &["Pretoria"]),
		Verdict::new(Color::Red, "missing: Pretoria | wrong: Johannesburg")
	);
}

#[test]
fn some_right_some_wrong_is_orange() {
	assert_eq!(
		judge_list("Pretoria, Paris", &["Pretoria", "Cape Town"]),
		Verdict::new(Color::Orange, "missing: Cape Town | wrong: Paris")
	);
}

#[test]
fn wrong_shown_as_typed() {
	assert_eq!(
		judge_list("Pretoria, Paris,, ", &["Pretoria"]),
		Verdict::new(Color::Orange, "wrong: Paris")
	);
}

#[test]
fn typo_item_is_orange_with_close() {
	assert_eq!(
		judge_list("Pretoria, Cape Town, Bloemfontain", &CAPITAL_LIST),
		Verdict::new(Color::Orange, "close: Bloemfontein")
	);
}

#[test]
fn exact_match_wins_over_typo_match() {
	assert_eq!(
		judge_list("Pretorio, Pretoria", &["Pretoria", "Pretorio"]).color,
		Color::Green
	);
}

#[test]
fn only_typo_item_is_orange_not_red() {
	assert_eq!(
		judge_list("Bloemfontain", &["Bloemfontein"]),
		Verdict::new(Color::Orange, "close: Bloemfontein")
	);
}

#[test]
fn repeated_item_matches_once() {
	assert_eq!(
		judge_list("Pretoria, Pretoria", &["Pretoria"]),
		Verdict::new(Color::Orange, "wrong: Pretoria")
	);
}

#[test]
fn empty_is_no_answer() {
	assert_eq!(
		judge_list("", &["Pretoria"]),
		Verdict::new(Color::Red, "no answer")
	);
	assert_eq!(
		judge_list(" , ,", &["Pretoria"]),
		Verdict::new(Color::Red, "no answer")
	);
}

#[test]
fn empty_expected_with_answer_is_all_wrong() {
	assert_eq!(
		judge_list("Paris", &[]),
		Verdict::new(Color::Red, "wrong: Paris")
	);
}
