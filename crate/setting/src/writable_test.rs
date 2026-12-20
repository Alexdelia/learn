use serde_json::json;

use crate::writable::{NOT_BARE, NULL_INSIDE, unwritable};

#[test]
fn nested_null_is_unwritable() {
	assert_eq!(unwritable("a", &json!({"b": null})), Some(NULL_INSIDE));
	assert_eq!(unwritable("a", &json!([1_i32, [null]])), Some(NULL_INSIDE));
}

#[test]
fn key_with_space_is_unwritable() {
	assert_eq!(unwritable("a b", &json!(1_i32)), Some(NOT_BARE));
}

#[test]
fn top_level_null_and_plain_list_are_writable() {
	assert_eq!(unwritable("a", &json!(null)), None);
	assert_eq!(unwritable("a", &json!([1_i32])), None);
	assert_eq!(unwritable("a", &json!({"b": {"c": 1_i32}})), None);
}
