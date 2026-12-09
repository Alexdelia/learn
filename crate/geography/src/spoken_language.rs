use serde::Deserialize;

use crate::share::Share;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SpokenLanguage {
	pub name: String,
	pub share: Share,
	#[serde(default)]
	pub source: String,
	pub year: u16,
}
