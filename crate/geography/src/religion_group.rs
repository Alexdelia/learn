use core::fmt;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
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
