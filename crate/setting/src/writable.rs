use serde_json::Value;

use crate::error::Error;

pub const NULL_INSIDE: &str = "null inside a list or object";
pub const NOT_BARE: &str = "not a bare TOML key";

#[must_use]
pub fn unwritable(key: &str, value: &Value) -> Option<&'static str> {
	if !is_bare(key) {
		Some(NOT_BARE)
	} else if holds_null_inside(value) {
		Some(NULL_INSIDE)
	} else {
		None
	}
}

pub(crate) fn check_bare(key: &str) -> Result<(), Error> {
	if is_bare(key) {
		Ok(())
	} else {
		Err(Error::BadKey(key.to_owned()))
	}
}

fn is_bare(key: &str) -> bool {
	!key.is_empty()
		&& key
			.chars()
			.all(|letter| letter.is_ascii_alphanumeric() || letter == '_' || letter == '-')
}

fn holds_null_inside(value: &Value) -> bool {
	value
		.as_array()
		.is_some_and(|item_list| item_list.iter().any(is_or_holds_null))
		|| value
			.as_object()
			.is_some_and(|entry_map| entry_map.values().any(is_or_holds_null))
}

fn is_or_holds_null(value: &Value) -> bool {
	value.is_null() || holds_null_inside(value)
}
