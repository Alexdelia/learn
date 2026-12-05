use serde_json::{Number, Value};
use toml_edit::{Array, InlineTable};

use crate::error::Error;

pub(crate) fn to_toml_value(key: &str, value: &Value) -> Result<Option<toml_edit::Value>, Error> {
	convert(key, value.clone())
}

fn convert(key: &str, value: Value) -> Result<Option<toml_edit::Value>, Error> {
	match value {
		Value::Null => Ok(None),
		Value::Bool(flag) => Ok(Some(flag.into())),
		Value::Number(number) => Ok(Some(number_value(&number))),
		Value::String(text) => Ok(Some(text.into())),
		Value::Array(item_list) => item_list
			.into_iter()
			.map(|item| required(key, item))
			.collect::<Result<Array, _>>()
			.map(|array| Some(array.into())),
		Value::Object(entry_map) => entry_map
			.into_iter()
			.map(|(name, item)| required(key, item).map(|converted| (name, converted)))
			.collect::<Result<InlineTable, _>>()
			.map(|table| Some(table.into())),
	}
}

fn required(key: &str, item: Value) -> Result<toml_edit::Value, Error> {
	convert(key, item)?.ok_or_else(|| Error::NullInside(key.to_owned()))
}

fn number_value(number: &Number) -> toml_edit::Value {
	number
		.as_i64()
		.map_or_else(|| number.as_f64().unwrap_or_default().into(), Into::into)
}
