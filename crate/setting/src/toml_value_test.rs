use serde_json::{Value, json};

use crate::error::Error;
use crate::test_support::{float, int};
use crate::toml_value::to_toml_value;

fn converted(value: &Value) -> toml_edit::Value {
	to_toml_value("key", value).unwrap().unwrap()
}

#[test]
fn null_has_no_toml_form() {
	assert!(to_toml_value("key", &json!(null)).unwrap().is_none());
}

#[test]
fn bool_becomes_boolean() {
	assert_eq!(converted(&json!(true)).as_bool(), Some(true));
}

#[test]
fn integer_stays_integer() {
	assert_eq!(converted(&int(20)).as_integer(), Some(20));
}

#[test]
fn float_stays_float() {
	assert_eq!(converted(&float(0.9)).as_float(), Some(0.9_f64));
}

#[test]
fn integer_past_i64_becomes_float() {
	assert_eq!(
		converted(&json!(u64::MAX)).as_float(),
		Some(1.844_674_407_370_955_2e19_f64)
	);
}

#[test]
fn string_becomes_string() {
	assert_eq!(converted(&json!("10m")).as_str(), Some("10m"));
}

#[test]
fn array_becomes_array() {
	let value = converted(&json!(["10m", "1h"]));

	let item_list: Vec<_> = value
		.as_array()
		.unwrap()
		.iter()
		.map(|item| item.as_str().unwrap())
		.collect();
	assert_eq!(item_list, ["10m", "1h"]);
}

#[test]
fn object_becomes_inline_table() {
	let value = converted(&json!({"a": int(1)}));

	let table = value.as_inline_table().unwrap();
	assert_eq!(table.len(), 1);
	assert_eq!(table.get("a").unwrap().as_integer(), Some(1));
}

#[test]
fn null_in_array_is_error_naming_key() {
	assert_eq!(
		to_toml_value("relearning_step", &json!(["10m", null])).unwrap_err(),
		Error::NullInside("relearning_step".to_owned())
	);
}

#[test]
fn null_in_object_is_error_naming_key() {
	assert_eq!(
		to_toml_value("key", &json!({"a": null})).unwrap_err(),
		Error::NullInside("key".to_owned())
	);
}

#[test]
fn null_in_nested_list_is_error() {
	assert_eq!(
		to_toml_value("key", &json!([[int(1), null]])).unwrap_err(),
		Error::NullInside("key".to_owned())
	);
}
