use serde_json::{Value, json};

use crate::same_meaning::same_meaning;
use crate::test_support::{float, int};

#[test]
fn int_and_equal_float_are_same() {
	assert!(same_meaning(&int(20), &float(20.0)));
}

#[test]
fn int_and_different_float_differ() {
	assert!(!same_meaning(&int(20), &float(20.5)));
}

#[test]
fn zero_and_negative_zero_are_same() {
	assert!(same_meaning(&int(0), &float(-0.0)));
}

#[test]
fn big_integers_are_compared_exactly() {
	assert!(!same_meaning(
		&int(0x0020_0000_0000_0001),
		&int(0x0020_0000_0000_0000)
	));
}

#[test]
fn equal_integers_are_same() {
	assert!(same_meaning(&int(3), &int(3)));
}

#[test]
fn lists_compare_item_by_item() {
	assert!(same_meaning(
		&json!([int(1), "a"]),
		&json!([float(1.0), "a"])
	));
	assert!(!same_meaning(&json!([int(1), int(2)]), &json!([int(1)])));
	assert!(!same_meaning(
		&json!([int(1), int(2)]),
		&json!([int(1), int(3)])
	));
}

#[test]
fn objects_compare_key_by_key() {
	assert!(same_meaning(
		&json!({"a": int(1)}),
		&json!({"a": float(1.0)})
	));
	assert!(!same_meaning(&json!({"a": int(1)}), &json!({"b": int(1)})));
	assert!(!same_meaning(
		&json!({"a": int(1)}),
		&json!({"a": int(1), "b": int(2)})
	));
}

#[test]
fn values_of_other_types_differ() {
	assert!(!same_meaning(&json!("20"), &int(20)));
	assert!(!same_meaning(&Value::Null, &int(0)));
	assert!(same_meaning(&Value::Null, &Value::Null));
}
