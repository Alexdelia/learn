use crate::area::{label, value};
use crate::tenth::Tenth;

#[test]
fn label_rounds_like_population() {
	assert_eq!(label(Tenth(5_516_950), 2024), "551,695 km2 (2024)");
}

#[test]
fn label_of_small_and_large_area() {
	assert_eq!(label(Tenth(20), 2023), "2 km2 (2023)");
	assert_eq!(label(Tenth(170_982_460), 2024), "17,098,246 km2 (2024)");
}

#[test]
fn tenth_label() {
	assert_eq!(label(Tenth(4), 2024), "0.4 km2 (2024)");
	assert_eq!(label(Tenth(5_516_955), 2024), "551,695.5 km2 (2024)");
}

#[test]
fn whole_label_without_decimal() {
	assert_eq!(label(Tenth(5_516_950), 2024), "551,695 km2 (2024)");
}

#[test]
fn value_is_ungrouped_number_text() {
	assert_eq!(value(Tenth(4)), "0.4");
	assert_eq!(value(Tenth(5_516_950)), "551695");
	assert_eq!(value(Tenth(5_516_955)), "551695.5");
}
