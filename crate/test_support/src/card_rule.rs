extern crate alloc;

use alloc::collections::BTreeMap;

pub(crate) fn makes_card(front: &str, field: &BTreeMap<String, String>) -> bool {
	guard_of(front).is_none_or(|name| field.get(name).is_some_and(|value| !value.is_empty()))
}

fn guard_of(front: &str) -> Option<&str> {
	front
		.trim_start()
		.strip_prefix("{{#")
		.and_then(|rest| rest.split_once("}}"))
		.map(|(name, _)| name)
}
