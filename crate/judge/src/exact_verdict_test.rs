use crate::exact_verdict::judge_exact;
use crate::verdict::{Color, Verdict};

#[test]
fn same_code_green() {
	assert_eq!(judge_exact("fr", "FR"), Verdict::new(Color::Green, ""));
}

#[test]
fn one_letter_off_red() {
	assert_eq!(judge_exact("FE", "FR"), Verdict::new(Color::Red, "FR"));
}

#[test]
fn empty_is_no_answer() {
	assert_eq!(
		judge_exact("  ", "FR"),
		Verdict::new(Color::Red, "no answer")
	);
}
