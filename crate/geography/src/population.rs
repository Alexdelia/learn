const MILLION: u64 = 1_000_000;
const HUNDRED_MILLION_IN_TENTH: u64 = 1_000;
const TENTH_MILLION: u64 = 100_000;
const THOUSAND: u64 = 1_000;
const GROUP_SIZE: usize = 3;

#[must_use]
pub(crate) fn label(value: u64, year: u16) -> String {
	format!("{} ({year})", scaled(value))
}

#[must_use]
pub(crate) fn exact(value: u64) -> String {
	let digit_list: Vec<char> = value.to_string().chars().collect();
	digit_list
		.rchunks(GROUP_SIZE)
		.rev()
		.map(|group| group.iter().collect::<String>())
		.collect::<Vec<String>>()
		.join(",")
}

fn scaled(value: u64) -> String {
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
