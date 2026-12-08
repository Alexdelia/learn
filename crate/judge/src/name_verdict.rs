use crate::fold::fold;
use crate::typo::is_typo;
use crate::verdict::{Color, Verdict};

#[must_use]
pub fn judge_name(typed: &str, official: &str, variant_list: &[&str]) -> Verdict {
	let answer = fold(typed);
	let expected = fold(official);
	if answer.is_empty() {
		Verdict::no_answer()
	} else if answer == expected {
		Verdict::new(Color::Green, "")
	} else if variant_list.iter().any(|variant| fold(variant) == answer) {
		Verdict::new(Color::Orange, &format!("variant, official is {official}"))
	} else if is_typo(&answer, &expected) {
		Verdict::new(Color::Orange, &format!("close: {official}"))
	} else {
		Verdict::new(Color::Red, "")
	}
}
