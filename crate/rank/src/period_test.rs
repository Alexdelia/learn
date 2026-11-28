use jiff::civil::date;

use crate::period::{Period, last_twelve_months};

#[test]
fn twelve_full_months_before_today() {
	assert_eq!(
		last_twelve_months(date(2026, 11, 28)),
		Period {
			first: date(2025, 11, 1),
			last: date(2026, 10, 31),
		}
	);
}

#[test]
fn january_crosses_year() {
	assert_eq!(
		last_twelve_months(date(2027, 1, 5)),
		Period {
			first: date(2026, 1, 1),
			last: date(2026, 12, 31),
		}
	);
}
