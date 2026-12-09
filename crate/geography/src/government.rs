use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Government {
	#[serde(default, rename = "control")]
	pub control_list: Vec<String>,
	pub name: String,
	pub since: String,
	#[serde(default)]
	pub source: String,
}
