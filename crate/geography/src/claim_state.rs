use core::fmt;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum ClaimState {
	#[serde(rename = "disputed")]
	Disputed,
	#[serde(rename = "frozen")]
	Frozen,
	#[serde(rename = "rejected by referendum")]
	RejectedByReferendum,
	#[serde(rename = "under UN process")]
	UnderUnProcess,
}

impl fmt::Display for ClaimState {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match *self {
			Self::Disputed => "disputed",
			Self::Frozen => "frozen",
			Self::RejectedByReferendum => "rejected by referendum",
			Self::UnderUnProcess => "under UN process",
		})
	}
}
