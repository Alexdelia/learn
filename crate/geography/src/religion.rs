use serde::Deserialize;

use crate::religion_group::ReligionGroup;
use crate::share::Share;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Religion {
	pub group: ReligionGroup,
	pub share: Share,
	#[serde(default)]
	pub source: String,
	pub year: u16,
}
