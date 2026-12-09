use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Currency {
	pub code: Option<String>,
	pub name: String,
	pub symbol: Option<String>,
}
