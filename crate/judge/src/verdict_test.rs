use crate::verdict::{Color, Verdict};

#[test]
fn new_keeps_color_and_message() {
	let verdict = Verdict::new(Color::Orange, "close: Paris");
	assert_eq!(verdict.color, Color::Orange);
	assert_eq!(verdict.message, "close: Paris");
}

#[test]
fn no_answer_is_red() {
	assert_eq!(Verdict::no_answer(), Verdict::new(Color::Red, "no answer"));
}
