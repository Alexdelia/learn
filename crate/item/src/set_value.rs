use toml_edit::{Item, TableLike, Value};

pub(crate) fn set_value(target: &mut dyn TableLike, key: &str, mut new_value: Value) {
	if let Some(old_value) = target.get(key).and_then(Item::as_value) {
		*new_value.decor_mut() = old_value.decor().clone();
	}
	let _replaced = target.insert(key, Item::Value(new_value));
}
