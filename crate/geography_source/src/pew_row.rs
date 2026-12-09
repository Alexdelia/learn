use serde::{Deserialize, Serialize};

use crate::religion_group::ReligionGroup;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PewRow {
	pub alpha_3: String,
	pub group: ReligionGroup,
	pub share: u16,
	pub year: u16,
}
