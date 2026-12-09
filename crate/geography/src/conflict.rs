use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Conflict {
	pub end: Option<String>,
	pub outcome: String,
	#[serde(rename = "side")]
	pub side_list: Vec<String>,
	#[serde(default)]
	pub source: String,
	pub start: String,
}
