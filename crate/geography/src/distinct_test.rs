use crate::distinct::distinct;

#[test]
fn keeps_first_occurrence_in_order() {
	assert_eq!(distinct(["b", "a", "b", "c", "a"]), ["b", "a", "c"]);
}

#[test]
fn empty_stays_empty() {
	assert_eq!(distinct([]), Vec::<&str>::new());
}
