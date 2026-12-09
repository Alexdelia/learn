use serde::Deserialize;

use crate::capital_role::CapitalRole;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Capital {
	pub city: String,
	pub note: Option<String>,
	pub role: CapitalRole,
}
