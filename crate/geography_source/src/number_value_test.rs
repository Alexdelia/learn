use crate::number_value::{decimal_value, integer_value};

#[test]
fn integer_prints_plain() {
	assert_eq!(integer_value(68_551_653).to_string(), "68551653");
}

#[test]
fn integer_saturates_past_signed_range() {
	assert_eq!(integer_value(u64::MAX).to_string(), i64::MAX.to_string());
}

#[test]
fn decimal_keeps_one_decimal() {
	assert_eq!(decimal_value(5_516_950).to_string(), "551695.0");
	assert_eq!(decimal_value(4).to_string(), "0.4");
	assert_eq!(decimal_value(553).to_string(), "55.3");
}

#[test]
fn decimal_of_large_area_is_not_scientific() {
	assert_eq!(decimal_value(170_982_460).to_string(), "17098246.0");
}
