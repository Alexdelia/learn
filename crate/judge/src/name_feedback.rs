use crate::feedback::{Feedback, Item, Mark};
use crate::fold::fold;
use crate::letter_diff::letter_diff;
use crate::shown_text::shown_text;
use crate::typo::is_typo;

#[must_use]
pub fn name_feedback(typed: &str, official: &str, variant_list: &[&str]) -> Feedback {
	let answer = fold(typed);
	let expected = fold(official);
	let shown = shown_text(typed);
	if answer.is_empty() {
		Feedback::no_answer(&[official])
	} else if answer == expected {
		Feedback::item(Item::typed(Mark::Right, &shown))
	} else if variant_list.iter().any(|variant| fold(variant) == answer) {
		Feedback::item(Item::typed(Mark::Variant, &shown))
			.with_note(&format!("official: {official}"))
	} else if is_typo(&answer, &expected) {
		Feedback::item(Item {
			mark: Mark::Close,
			piece_list: letter_diff(&shown, official),
			right: None,
		})
	} else {
		Feedback::item(Item::struck(&shown, Some(official)))
	}
}
