use crate::feedback::{Feedback, Item, Mark, Scale, Tick};
use crate::share_feedback::share_feedback;

fn tick(value: i64, label: &str) -> Tick {
	Tick {
		label: label.to_owned(),
		value,
	}
}

fn readable(mark: Mark, text: &str, right: &str, gap: i64, label: &str) -> Feedback {
	Feedback {
		item_list: vec![Item {
			right: Some(right.to_owned()),
			..Item::typed(mark, text)
		}],
		note: None,
		scale: Some(Scale {
			close_limit: 5,
			gap,
			label: label.to_owned(),
			range: 15,
			tick_list: vec![
				tick(-10, "-10"),
				tick(-5, "-5"),
				tick(0, "0"),
				tick(5, "+5"),
				tick(10, "+10"),
			],
			wrong_limit: 10,
		}),
	}
}

fn unreadable(typed: &str, real_text: &str) -> Feedback {
	Feedback::item(Item::struck(typed, Some(real_text))).with_note("unreadable")
}

#[test]
fn limit_is_inclusive() {
	assert_eq!(
		share_feedback("40", 35),
		readable(Mark::Right, "40", "35%", 5, "+5pp")
	);
}

#[test]
fn percent_sign_is_accepted() {
	assert_eq!(
		share_feedback("45%", 35),
		readable(Mark::Close, "45%", "35%", 10, "+10pp")
	);
}

#[test]
fn far_under_is_wrong_not_struck() {
	assert_eq!(
		share_feedback("24", 35),
		readable(Mark::Wrong, "24", "35%", -11, "-11pp")
	);
}

#[test]
fn exact_has_zero_label() {
	assert_eq!(
		share_feedback("35", 35),
		readable(Mark::Right, "35", "35%", 0, "0pp")
	);
}

#[test]
fn fraction_is_unreadable() {
	assert_eq!(share_feedback("35.5", 35), unreadable("35.5", "35%"));
}

#[test]
fn empty_is_no_answer() {
	assert_eq!(share_feedback("", 35), Feedback::no_answer(&["35%"]));
}

#[test]
fn spaced_percent_is_accepted() {
	assert_eq!(
		share_feedback(" 40 % ", 35),
		readable(Mark::Right, "40 %", "35%", 5, "+5pp")
	);
}

#[test]
fn trailing_comma_is_readable() {
	assert_eq!(
		share_feedback("40,", 35),
		readable(Mark::Right, "40", "35%", 5, "+5pp")
	);
}

#[test]
fn real_zero_is_judged() {
	assert_eq!(
		share_feedback("3", 0),
		readable(Mark::Right, "3", "0%", 3, "+3pp")
	);
}

#[test]
fn other_text_is_unreadable() {
	for typed in ["abc", "%", "4 0", "40%%", "-5", "+5", "40 pp", "%40"] {
		assert_eq!(share_feedback(typed, 35), unreadable(typed, "35%"));
	}
}

#[test]
fn huge_number_saturates() {
	let feedback = share_feedback("99999999999999999999999", 35);
	assert_eq!(feedback.scale.unwrap().gap, i64::MAX - 35);
}
