use serde::Deserialize;

use crate::spoken_language::SpokenLanguage;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Language {
	#[serde(default, rename = "minority")]
	pub minority_list: Vec<String>,
	#[serde(default, rename = "official")]
	pub official_list: Vec<String>,
	#[serde(default, rename = "second")]
	pub second_list: Vec<String>,
	#[serde(default)]
	pub source: String,
	#[serde(default, rename = "spoken")]
	pub spoken_list: Vec<SpokenLanguage>,
}
