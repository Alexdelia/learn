pub(crate) fn drawn_height(width: u64, height: u64, thumbwidth: u64) -> Option<u32> {
	u128::from(height)
		.saturating_mul(u128::from(thumbwidth))
		.checked_div(u128::from(width))
		.map(|rows| u32::try_from(rows).unwrap_or(u32::MAX))
		.filter(|rows| *rows > 0)
}
