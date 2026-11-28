use core::fmt;
use core::str::FromStr;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
	Alloy = 1,
	Element = 0,
}

impl fmt::Display for Kind {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match *self {
			Self::Alloy => "alloy",
			Self::Element => "element",
		})
	}
}

impl FromStr for Kind {
	type Err = String;

	fn from_str(text: &str) -> Result<Self, Self::Err> {
		match text {
			"alloy" => Ok(Self::Alloy),
			"element" => Ok(Self::Element),
			_ => Err(format!("unknown kind {text}")),
		}
	}
}
