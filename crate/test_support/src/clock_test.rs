use clock::Clock as _;
use jiff::Zoned;
use jiff::civil::date;
use jiff::tz::TimeZone;

use crate::clock::FakeClock;

#[test]
fn now_is_the_fixed_instant() {
	let zoned: Zoned = date(2026, 11, 28)
		.at(10, 0, 0, 0)
		.to_zoned(TimeZone::UTC)
		.unwrap();

	assert_eq!(FakeClock::at(zoned.clone()).now(), zoned);
}
