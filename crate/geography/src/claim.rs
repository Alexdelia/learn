use core::fmt;

use serde::Deserialize;

use crate::claim_state::ClaimState;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ClaimScope {
	Part,
	Whole,
}

impl fmt::Display for ClaimScope {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match *self {
			Self::Part => "part",
			Self::Whole => "whole",
		})
	}
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Claim {
	pub claimant: String,
	pub scope: ClaimScope,
	pub since: String,
	pub state: ClaimState,
}
