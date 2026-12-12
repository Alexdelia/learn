use crate::count::parse_count;
use crate::feedback::Feedback;
use crate::fold::fold;
use crate::gap_feedback::{Limit, gap_feedback};
use crate::short_number::short_number;

const LIMIT: Limit = Limit {
	close: 15,
	unit: "%",
	wrong: 30,
};
const PERCENT: u128 = 100;

#[must_use]
pub fn number_feedback(typed: &str, real: u64) -> Feedback {
	let right = short_number(real);
	if fold(typed).is_empty() {
		Feedback::no_answer(&[&right])
	} else if real == 0 {
		Feedback::unreadable(typed)
	} else {
		let gap = parse_count(typed).map(|count| percent_gap(count, real));
		gap_feedback(typed, &right, gap, LIMIT)
	}
}

fn percent_gap(count: u64, real: u64) -> i64 {
	let magnitude = i64::try_from(rounded_percent(count.abs_diff(real), real)).unwrap_or(i64::MAX);
	if count < real {
		magnitude.saturating_neg()
	} else {
		magnitude
	}
}

fn rounded_percent(gap: u64, real: u64) -> u128 {
	let real_wide = u128::from(real);
	u128::from(gap)
		.saturating_mul(PERCENT)
		.saturating_mul(2)
		.saturating_add(real_wide)
		.checked_div(real_wide.saturating_mul(2))
		.unwrap_or_default()
}
