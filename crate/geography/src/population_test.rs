use crate::population::{exact, label};

#[test]
fn label_appends_the_year_to_the_short_number() {
	assert_eq!(label(68_373_433, 2025), "68.4 M (2025)");
}

#[test]
fn exact_groups_by_thousand() {
	assert_eq!(exact(68_373_433), "68,373,433");
	assert_eq!(exact(1_000), "1,000");
	assert_eq!(exact(999), "999");
	assert_eq!(exact(0), "0");
}
