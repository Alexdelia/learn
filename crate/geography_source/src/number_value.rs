use toml_edit::Value;

pub(crate) fn integer_value(count: u64) -> Value {
	Value::from(i64::try_from(count).unwrap_or(i64::MAX))
}

pub(crate) fn decimal_value(tenth: u64) -> Value {
	Value::from(
		geography::Tenth(tenth)
			.to_string()
			.parse::<f64>()
			.unwrap_or_default(),
	)
}
