use crate::count::parse_count;

#[test]
fn millions_with_decimal_and_space() {
	assert_eq!(parse_count("68.4 m"), Some(68_400_000));
	assert_eq!(parse_count("68M"), Some(68_000_000));
}

#[test]
fn thousands() {
	assert_eq!(parse_count("450k"), Some(450_000));
}

#[test]
fn billions() {
	assert_eq!(parse_count("1.4B"), Some(1_400_000_000));
}

#[test]
fn grouped_digits() {
	assert_eq!(parse_count("68 400 000"), Some(68_400_000));
}

#[test]
fn plain_number() {
	assert_eq!(parse_count("  1234 "), Some(1_234));
	assert_eq!(parse_count("1.0"), Some(1));
	assert_eq!(parse_count("1.2000k"), Some(1_200));
}

#[test]
fn trailing_comma_and_space_are_ignored() {
	assert_eq!(parse_count("68M,"), Some(68_000_000));
	assert_eq!(parse_count("  68 M , "), Some(68_000_000));
}

#[test]
fn leftover_fraction_is_none() {
	assert_eq!(parse_count("1.5"), None);
	assert_eq!(parse_count("1.2345k"), None);
}

#[test]
fn comma_decimal_is_none() {
	assert_eq!(parse_count("68,4M"), None);
}

#[test]
fn unknown_unit_is_none() {
	assert_eq!(parse_count("68 millions"), None);
	assert_eq!(parse_count("68x"), None);
}

#[test]
fn not_a_number_is_none() {
	assert_eq!(parse_count("abc"), None);
	assert_eq!(parse_count(""), None);
	assert_eq!(parse_count("m"), None);
	assert_eq!(parse_count("."), None);
	assert_eq!(parse_count(".5m"), None);
	assert_eq!(parse_count("1.2.3"), None);
}

#[test]
fn sign_exponent_and_special_are_none() {
	assert_eq!(parse_count("-5"), None);
	assert_eq!(parse_count("+5"), None);
	assert_eq!(parse_count("1e5"), None);
	assert_eq!(parse_count("inf"), None);
	assert_eq!(parse_count("nan"), None);
}

#[test]
fn overflow_is_none() {
	assert_eq!(parse_count("18446744073709551615"), Some(u64::MAX));
	assert_eq!(parse_count("18446744073709551616"), None);
	assert_eq!(parse_count(&"9".repeat(400)), None);
	assert_eq!(parse_count("99999999999b"), None);
}
