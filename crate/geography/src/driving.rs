use core::fmt;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Driving {
	Left,
	Right,
}

impl fmt::Display for Driving {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match *self {
			Self::Left => "left",
			Self::Right => "right",
		})
	}
}
