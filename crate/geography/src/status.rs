use serde::Deserialize;

use crate::dated::Dated;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum UnStatus {
	Member,
	#[default]
	None,
	Observer,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Recognition {
	pub count: Dated<u16>,
	#[serde(default)]
	pub not_recognized_by: Vec<String>,
}
