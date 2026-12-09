use crate::fold::fold;
use crate::verdict::{Color, Verdict};

#[must_use]
pub fn judge_exact(typed: &str, expected: &str) -> Verdict {
	let folded = fold(typed);
	if folded.is_empty() {
		Verdict::no_answer()
	} else if folded == fold(expected) {
		Verdict::new(Color::Green, "")
	} else {
		Verdict::new(Color::Red, expected)
	}
}
