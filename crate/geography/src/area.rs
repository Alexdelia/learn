use crate::population::exact;
use crate::tenth::Tenth;

#[must_use]
pub(crate) fn label(area: Tenth, year: u16) -> String {
	format!("{} km2 ({year})", with_decimal(exact(area.whole()), area))
}

#[must_use]
pub(crate) fn value(area: Tenth) -> String {
	with_decimal(area.whole().to_string(), area)
}

fn with_decimal(whole: String, area: Tenth) -> String {
	match area.decimal() {
		0 => whole,
		decimal => format!("{whole}.{decimal}"),
	}
}
