use crate::largest_remainder::largest_remainder;

#[test]
fn exact_values_unchanged() {
	assert_eq!(largest_remainder(&[500, 300, 200], 100), vec![5, 3, 2]);
}

#[test]
fn half_up_excess_given_to_largest_remainder_only() {
	assert_eq!(
		largest_remainder(&[3335, 3335, 3330], 10),
		vec![334, 333, 333]
	);
}

#[test]
fn missing_unit_given_to_largest_remainders() {
	assert_eq!(
		largest_remainder(&[3333, 3333, 3334], 10),
		vec![333, 333, 334]
	);
}

#[test]
fn total_rounded_half_up() {
	assert_eq!(largest_remainder(&[14, 1], 10), vec![2, 0]);
	assert_eq!(largest_remainder(&[4], 10), vec![0]);
}

#[test]
fn empty_list_is_empty() {
	assert_eq!(largest_remainder(&[], 10), Vec::<u64>::new());
}
