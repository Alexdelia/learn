use crate::feedback::{Feedback, Item, Mark};
use crate::fold::fold;
use crate::shown_text::shown_text;

#[must_use]
pub fn exact_feedback(typed: &str, expected: &str) -> Feedback {
	let folded = fold(typed);
	let shown = shown_text(typed);
	if folded.is_empty() {
		Feedback::no_answer(&[expected])
	} else if folded == fold(expected) {
		Feedback::item(Item::typed(Mark::Right, &shown))
	} else {
		Feedback::item(Item::struck(&shown, Some(expected)))
	}
}
