const MILLION: u64 = 1_000_000;
const HUNDRED_MILLION_IN_TENTH: u64 = 1_000;
const TENTH_MILLION: u64 = 100_000;
const THOUSAND: u64 = 1_000;

#[must_use]
pub fn short_number(value: u64) -> String {
	let thousand = rounded(value, THOUSAND);
	let tenth = rounded(value, TENTH_MILLION);
	if tenth >= HUNDRED_MILLION_IN_TENTH {
		format!("{} M", rounded(value, MILLION))
	} else if thousand >= THOUSAND {
		format!(
			"{}.{} M",
			tenth.checked_div(10).unwrap_or_default(),
			tenth.checked_rem(10).unwrap_or_default()
		)
	} else if value >= THOUSAND {
		format!("{thousand} k")
	} else {
		value.to_string()
	}
}

fn rounded(value: u64, unit: u64) -> u64 {
	value
		.saturating_add(unit.checked_div(2).unwrap_or_default())
		.checked_div(unit)
		.unwrap_or_default()
}
