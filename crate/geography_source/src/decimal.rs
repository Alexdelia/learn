const ZERO: char = '0';
const HALF: char = '5';

pub(crate) fn scaled(text: &str, exponent: i8) -> Option<u64> {
	let unsigned = text.strip_prefix('+').unwrap_or(text);
	let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
	let digit_text = format!("{whole}{fraction}");
	if digit_text.is_empty() || !digit_text.bytes().all(|byte| byte.is_ascii_digit()) {
		return None;
	}
	let point = isize::try_from(whole.len())
		.unwrap_or(isize::MAX)
		.saturating_add(isize::from(exponent));
	let split = usize::try_from(point).unwrap_or_default();
	let lead = usize::try_from(point.saturating_neg()).unwrap_or_default();
	let padded = format!(
		"{}{digit_text}{}",
		ZERO.to_string().repeat(lead),
		ZERO.to_string().repeat(split)
	);
	let integer: u64 = format!("{ZERO}{}", padded.chars().take(split).collect::<String>())
		.parse()
		.ok()?;
	let round_up = padded.chars().nth(split).unwrap_or(ZERO) >= HALF;
	integer.checked_add(u64::from(round_up))
}
