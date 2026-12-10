use core::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ReligionGroup {
	Buddhist,
	Christian,
	Hindu,
	Jewish,
	Muslim,
	Other,
	Unaffiliated,
}

impl ReligionGroup {
	#[must_use]
	pub const fn key(self) -> &'static str {
		match self {
			Self::Buddhist => "buddhist",
			Self::Christian => "christian",
			Self::Hindu => "hindu",
			Self::Jewish => "jewish",
			Self::Muslim => "muslim",
			Self::Other => "other",
			Self::Unaffiliated => "unaffiliated",
		}
	}
}

impl fmt::Display for ReligionGroup {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match *self {
			Self::Buddhist => "Buddhist",
			Self::Christian => "Christian",
			Self::Hindu => "Hindu",
			Self::Jewish => "Jewish",
			Self::Muslim => "Muslim",
			Self::Other => "Other religions",
			Self::Unaffiliated => "Unaffiliated",
		})
	}
}
