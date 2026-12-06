use core::cmp::Ordering;

use serde_json::Value;

#[must_use]
pub fn same_meaning(left: &Value, right: &Value) -> bool {
	same_number(left, right)
		.or_else(|| same_list(left, right))
		.or_else(|| same_object(left, right))
		.unwrap_or_else(|| left == right)
}

fn same_number(left: &Value, right: &Value) -> Option<bool> {
	if !(left.is_number() && right.is_number() && (left.is_f64() || right.is_f64())) {
		return None;
	}
	left.as_f64()
		.zip(right.as_f64())
		.map(|(left_float, right_float)| {
			left_float.partial_cmp(&right_float) == Some(Ordering::Equal)
		})
}

fn same_list(left: &Value, right: &Value) -> Option<bool> {
	left.as_array()
		.zip(right.as_array())
		.map(|(left_list, right_list)| {
			left_list.len() == right_list.len()
				&& left_list
					.iter()
					.zip(right_list)
					.all(|(left_item, right_item)| same_meaning(left_item, right_item))
		})
}

fn same_object(left: &Value, right: &Value) -> Option<bool> {
	left.as_object()
		.zip(right.as_object())
		.map(|(left_map, right_map)| {
			left_map.len() == right_map.len()
				&& left_map.iter().all(|(key, left_item)| {
					right_map
						.get(key)
						.is_some_and(|right_item| same_meaning(left_item, right_item))
				})
		})
}
