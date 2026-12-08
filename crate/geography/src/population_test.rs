use crate::population::{exact, label};

#[test]
fn label_one_decimal_below_hundred_million() {
	assert_eq!(label(68_373_433, 2025), "68.4 M (2025)");
	assert_eq!(label(8_900_000, 2024), "8.9 M (2024)");
	assert_eq!(label(1_000_000, 2024), "1.0 M (2024)");
}

#[test]
fn label_integer_from_hundred_million() {
	assert_eq!(label(100_000_000, 2024), "100 M (2024)");
	assert_eq!(label(1_428_627_663, 2023), "1429 M (2023)");
}

#[test]
fn label_rounds_half_up() {
	assert_eq!(label(68_350_000, 2025), "68.4 M (2025)");
	assert_eq!(label(68_349_999, 2025), "68.3 M (2025)");
	assert_eq!(label(100_500_000, 2025), "101 M (2025)");
	assert_eq!(label(100_499_999, 2025), "100 M (2025)");
}

#[test]
fn label_thousands_below_one_million() {
	assert_eq!(label(57_000, 2024), "57 k (2024)");
	assert_eq!(label(56_500, 2024), "57 k (2024)");
	assert_eq!(label(1_000, 2024), "1 k (2024)");
	assert_eq!(label(999_499, 2024), "999 k (2024)");
}

#[test]
fn label_plain_below_one_thousand() {
	assert_eq!(label(800, 2024), "800 (2024)");
	assert_eq!(label(0, 2024), "0 (2024)");
}

#[test]
fn label_does_not_overflow_at_maximum() {
	assert!(label(u64::MAX, 2024).ends_with(" M (2024)"));
}

#[test]
fn exact_groups_by_thousand() {
	assert_eq!(exact(68_373_433), "68,373,433");
	assert_eq!(exact(1_000), "1,000");
	assert_eq!(exact(999), "999");
	assert_eq!(exact(0), "0");
}

#[test]
fn label_rounds_before_choosing_the_unit() {
	assert_eq!(label(99_949_999, 2025), "99.9 M (2025)");
	assert_eq!(label(99_950_000, 2025), "100 M (2025)");
	assert_eq!(label(99_999_999, 2025), "100 M (2025)");
	assert_eq!(label(999_499, 2025), "999 k (2025)");
	assert_eq!(label(999_500, 2025), "1.0 M (2025)");
	assert_eq!(label(999_999, 2025), "1.0 M (2025)");
	assert_eq!(label(1_000_000, 2025), "1.0 M (2025)");
	assert_eq!(label(999, 2025), "999 (2025)");
	assert_eq!(label(1_000, 2025), "1 k (2025)");
	assert_eq!(label(1_499, 2025), "1 k (2025)");
	assert_eq!(label(1_500, 2025), "2 k (2025)");
}
