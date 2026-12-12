use crate::short_number::short_number;

#[test]
fn one_decimal_below_hundred_million() {
	assert_eq!(short_number(68_373_433), "68.4 M");
	assert_eq!(short_number(8_900_000), "8.9 M");
	assert_eq!(short_number(1_000_000), "1.0 M");
}

#[test]
fn integer_from_hundred_million() {
	assert_eq!(short_number(100_000_000), "100 M");
	assert_eq!(short_number(1_428_627_663), "1429 M");
}

#[test]
fn rounds_half_up() {
	assert_eq!(short_number(68_350_000), "68.4 M");
	assert_eq!(short_number(68_349_999), "68.3 M");
	assert_eq!(short_number(100_500_000), "101 M");
	assert_eq!(short_number(100_499_999), "100 M");
}

#[test]
fn thousands_below_one_million() {
	assert_eq!(short_number(57_000), "57 k");
	assert_eq!(short_number(56_500), "57 k");
	assert_eq!(short_number(1_000), "1 k");
	assert_eq!(short_number(999_499), "999 k");
}

#[test]
fn plain_below_one_thousand() {
	assert_eq!(short_number(800), "800");
	assert_eq!(short_number(0), "0");
}

#[test]
fn does_not_overflow_at_maximum() {
	assert!(short_number(u64::MAX).ends_with(" M"));
}

#[test]
fn rounds_before_choosing_the_unit() {
	assert_eq!(short_number(99_949_999), "99.9 M");
	assert_eq!(short_number(99_950_000), "100 M");
	assert_eq!(short_number(99_999_999), "100 M");
	assert_eq!(short_number(999_499), "999 k");
	assert_eq!(short_number(999_500), "1.0 M");
	assert_eq!(short_number(999_999), "1.0 M");
	assert_eq!(short_number(1_000_000), "1.0 M");
	assert_eq!(short_number(999), "999");
	assert_eq!(short_number(1_000), "1 k");
	assert_eq!(short_number(1_499), "1 k");
	assert_eq!(short_number(1_500), "2 k");
}
