use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorldBankRow {
	pub alpha_3: String,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub area_tenth: Option<u64>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub area_year: Option<u16>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub population: Option<u64>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub population_year: Option<u16>,
}
