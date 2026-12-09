use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WikidataRow {
	pub alpha_2: String,
	pub alpha_3: String,
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub ambiguous: Vec<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub area_tenth: Option<u64>,
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub currency: Vec<Currency>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub driving: Option<Driving>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub flag: Option<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ioc: Option<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub label: Option<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub map: Option<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub phone: Option<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub population: Option<u64>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub population_year: Option<u16>,
	pub qid: String,
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub tld: Vec<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub vehicle: Option<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub wikipedia: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Currency {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub code: Option<String>,
	pub name: String,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub symbol: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Driving {
	Left,
	Right,
}
