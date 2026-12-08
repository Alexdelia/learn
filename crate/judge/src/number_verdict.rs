use crate::count::parse_count;
use crate::fold::fold;
use crate::verdict::{Color, Verdict};

const GREEN_LIMIT: u128 = 15;
const ORANGE_LIMIT: u128 = 30;
const PERCENT: u128 = 100;

#[must_use]
pub fn judge_number(typed: &str, real: u64) -> Verdict {
	if fold(typed).is_empty() {
		return Verdict::no_answer();
	}
	let Some(count) = parse_count(typed) else {
		return unreadable();
	};
	let Some(percent) = rounded_percent(count.abs_diff(real), real) else {
		return unreadable();
	};
	let sign = if count < real && percent > 0 {
		'-'
	} else {
		'+'
	};
	Verdict::new(color(percent), &format!("off {sign}{percent}%"))
}

fn unreadable() -> Verdict {
	Verdict::new(Color::Red, "unreadable")
}

fn rounded_percent(gap: u64, real: u64) -> Option<u128> {
	let real_wide = u128::from(real);
	u128::from(gap)
		.saturating_mul(PERCENT)
		.saturating_mul(2)
		.saturating_add(real_wide)
		.checked_div(real_wide.saturating_mul(2))
}

const fn color(percent: u128) -> Color {
	if percent <= GREEN_LIMIT {
		Color::Green
	} else if percent <= ORANGE_LIMIT {
		Color::Orange
	} else {
		Color::Red
	}
}
