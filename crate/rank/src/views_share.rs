const BELOW: &str = "<0.1%";
const PERMILLE: u128 = 1000;
const PERCENT: u128 = 100;
const WHOLE_FROM_TENTHS: u128 = 100;

#[must_use]
pub(crate) fn views_share(item_views: u64, top_views: u64) -> String {
	let views = u128::from(item_views);
	let top = u128::from(top_views);
	if views.saturating_mul(PERMILLE) < top {
		return BELOW.to_owned();
	}
	match rounded(views.saturating_mul(PERMILLE), top) {
		Some(tenths) if tenths >= WHOLE_FROM_TENTHS => format!(
			"{}%",
			rounded(views.saturating_mul(PERCENT), top).unwrap_or_default()
		),
		Some(tenths) => one_decimal(tenths),
		None => BELOW.to_owned(),
	}
}

const fn rounded(numerator: u128, denominator: u128) -> Option<u128> {
	numerator
		.saturating_mul(2)
		.saturating_add(denominator)
		.checked_div(denominator.saturating_mul(2))
}

fn one_decimal(tenths: u128) -> String {
	let digits = format!("{tenths:02}");
	let (whole, decimal) = digits.split_at(digits.len().saturating_sub(1));
	format!("{whole}.{decimal}%")
}
