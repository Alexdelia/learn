use core::fmt;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Framing {
	Globe,
	Inset,
	Region,
}

impl fmt::Display for Framing {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match *self {
			Self::Globe => "globe",
			Self::Inset => "inset",
			Self::Region => "region",
		})
	}
}
