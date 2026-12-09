use crate::fold::fold;

const UNIT_LIST: [(char, usize); 3] = [('k', 3), ('m', 6), ('b', 9)];

#[must_use]
pub fn parse_count(typed: &str) -> Option<u64> {
	let compact: String = fold(typed)
		.chars()
		.filter(|letter| !letter.is_whitespace())
		.collect();
	let (digit_string, exponent) = UNIT_LIST
		.iter()
		.find_map(|&(unit, exponent)| {
			compact
				.strip_suffix(unit)
				.map(|digit_string| (digit_string, exponent))
		})
		.unwrap_or((compact.as_str(), 0));
	let (whole, raw_fraction) = digit_string.split_once('.').unwrap_or((digit_string, ""));
	let fraction = raw_fraction.trim_end_matches('0');
	let padding = exponent.checked_sub(fraction.len())?;
	if whole.is_empty() || !is_digit_string(whole) || !is_digit_string(fraction) {
		return None;
	}
	format!("{whole}{fraction}{}", "0".repeat(padding))
		.parse()
		.ok()
}

fn is_digit_string(text: &str) -> bool {
	text.chars().all(|letter| letter.is_ascii_digit())
}
