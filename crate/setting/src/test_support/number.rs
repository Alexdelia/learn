use serde_json::Value;

pub(crate) fn int(number: i64) -> Value {
	Value::from(number)
}

pub(crate) fn float(number: f64) -> Value {
	Value::from(number)
}
