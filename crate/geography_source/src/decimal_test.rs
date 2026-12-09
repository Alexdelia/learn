use crate::decimal::scaled;

#[test]
fn integer_kept() {
	assert_eq!(scaled("68551653", 0), Some(68_551_653));
}

#[test]
fn plus_sign_accepted() {
	assert_eq!(scaled("+42", 0), Some(42));
}

#[test]
fn fraction_rounds_half_up() {
	assert_eq!(scaled("74.5", 0), Some(75));
	assert_eq!(scaled("74.49", 0), Some(74));
}

#[test]
fn square_metres_to_square_kilometres() {
	assert_eq!(scaled("719100000", -6), Some(719));
	assert_eq!(scaled("440000", -6), Some(0));
	assert_eq!(scaled("500000", -6), Some(1));
}

#[test]
fn shift_past_every_digit_is_zero() {
	assert_eq!(scaled("9", -2), Some(0));
}

#[test]
fn percent_to_tenths() {
	assert_eq!(scaled("46.46761", 1), Some(465));
	assert_eq!(scaled("0.00865", 1), Some(0));
	assert_eq!(scaled("100", 1), Some(1000));
	assert_eq!(scaled("0", 1), Some(0));
}

#[test]
fn leading_point_accepted() {
	assert_eq!(scaled(".96", 1), Some(10));
}

#[test]
fn not_a_number_refused() {
	assert_eq!(scaled("", 0), None);
	assert_eq!(scaled(".", 0), None);
	assert_eq!(scaled("-5", 0), None);
	assert_eq!(scaled("1e21", 0), None);
	assert_eq!(scaled("1.2.3", 0), None);
}

#[test]
fn overflow_refused() {
	assert_eq!(scaled("99999999999999999999999", 0), None);
	assert_eq!(scaled("18446744073709551615.5", 0), None);
}
