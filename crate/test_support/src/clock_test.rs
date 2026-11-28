use core::time::Duration;

use clock::Clock as _;
use jiff::ZonedDateTime;
use jiff::civil::date;
use jiff::tz::TimeZone;

use crate::clock::FakeClock;

#[test]
fn now_is_the_fixed_instant() {
	let zoned: ZonedDateTime = date(2026, 11, 28)
		.at(10, 0, 0, 0)
		.to_zoned_datetime(TimeZone::UTC)
		.unwrap();

	assert_eq!(FakeClock::at(zoned.clone()).now(), zoned);
}

#[test]
fn fake_clock_records_sleep() {
	let zoned = date(2026, 11, 28)
		.at(10, 0, 0, 0)
		.to_zoned_datetime(TimeZone::UTC)
		.unwrap();
	let fake = FakeClock::at(zoned);

	fake.sleep(Duration::from_secs(30));
	fake.sleep(Duration::from_secs(1));

	assert_eq!(
		fake.sleep_list(),
		[Duration::from_secs(30), Duration::from_secs(1)]
	);
}
