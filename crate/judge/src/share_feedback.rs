use crate::feedback::Feedback;
use crate::fold::fold;
use crate::gap_feedback::{Limit, gap_feedback};
use crate::shown_text::shown_text;

const LIMIT: Limit = Limit {
	close: 5,
	unit: "pp",
	wrong: 10,
};

#[must_use]
pub fn share_feedback(typed: &str, real: u64) -> Feedback {
	let right = format!("{real}%");
	if fold(typed).is_empty() {
		Feedback::no_answer(&[&right])
	} else {
		let real_point = i64::try_from(real).unwrap_or(i64::MAX);
		let gap = parse_share(typed).map(|point| point.saturating_sub(real_point));
		gap_feedback(typed, &right, gap, LIMIT)
	}
}

fn parse_share(typed: &str) -> Option<i64> {
	let shown = shown_text(typed);
	let digit_string = shown.strip_suffix('%').unwrap_or(&shown).trim_end();
	if digit_string.is_empty() || !digit_string.chars().all(|letter| letter.is_ascii_digit()) {
		return None;
	}
	Some(digit_string.parse().unwrap_or(i64::MAX))
}
