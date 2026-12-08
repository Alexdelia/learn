use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dated<T> {
	#[serde(default)]
	pub source: String,
	pub value: T,
	pub year: u16,
}
