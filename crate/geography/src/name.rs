use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Name {
	#[serde(default, rename = "former")]
	pub former_list: Vec<String>,
	#[serde(default, rename = "local")]
	pub local_list: Vec<String>,
	pub long: Option<String>,
	#[serde(default)]
	pub official: String,
	#[serde(default, rename = "variant")]
	pub variant_list: Vec<String>,
}
