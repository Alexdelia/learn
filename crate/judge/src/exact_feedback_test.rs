use crate::exact_feedback::exact_feedback;
use crate::feedback::{Feedback, Item, Mark};

#[test]
fn different_is_struck_with_right() {
	assert_eq!(
		exact_feedback("SW", "CH"),
		Feedback::item(Item::struck("SW", Some("CH")))
	);
}

#[test]
fn same_folded_is_right_in_typed_form() {
	assert_eq!(
		exact_feedback("ch", "CH"),
		Feedback::item(Item::typed(Mark::Right, "ch"))
	);
}

#[test]
fn empty_is_no_answer() {
	assert_eq!(exact_feedback(" , ", "CH"), Feedback::no_answer(&["CH"]));
}
