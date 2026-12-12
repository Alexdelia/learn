use crate::feedback::{Mark, Scale, Tick};

pub(crate) fn scale(gap: i64, close_limit: u8, wrong_limit: u8, unit: &str) -> Scale {
	Scale {
		close_limit,
		gap,
		label: format!("{}{unit}", signed(gap)),
		range: range(wrong_limit),
		tick_list: [
			i64::from(wrong_limit).saturating_neg(),
			i64::from(close_limit).saturating_neg(),
			0,
			i64::from(close_limit),
			i64::from(wrong_limit),
		]
		.into_iter()
		.map(|value| Tick {
			label: signed(value),
			value,
		})
		.collect(),
		wrong_limit,
	}
}

pub(crate) fn mark(gap: i64, close_limit: u8, wrong_limit: u8) -> Mark {
	let distance = gap.unsigned_abs();
	if distance <= u64::from(close_limit) {
		Mark::Right
	} else if distance <= u64::from(wrong_limit) {
		Mark::Close
	} else {
		Mark::Wrong
	}
}

fn range(wrong_limit: u8) -> u8 {
	u16::from(wrong_limit)
		.saturating_mul(3)
		.checked_div(2)
		.and_then(|value| u8::try_from(value).ok())
		.unwrap_or(u8::MAX)
}

fn signed(value: i64) -> String {
	if value == 0 {
		String::from("0")
	} else {
		format!("{value:+}")
	}
}
