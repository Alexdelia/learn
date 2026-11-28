#[must_use]
pub fn label(rank: u16, total: u16) -> String {
	let least = total.saturating_sub(rank).saturating_add(1);
	format!(
		"{} most known / {} least known of {total}",
		ordinal(rank),
		ordinal(least),
	)
}

fn ordinal(number: u16) -> String {
	let suffix = match (number.rem_euclid(100), number.rem_euclid(10)) {
		(11..=13, _) => "th",
		(_, 1) => "st",
		(_, 2) => "nd",
		(_, 3) => "rd",
		_ => "th",
	};
	format!("{number}{suffix}")
}
