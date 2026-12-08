use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ClaimScope {
	Part,
	Whole,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Claim {
	pub claimant: String,
	pub scope: ClaimScope,
	pub since: String,
	pub state: String,
}
