use core::fmt;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Independence {
	pub date: String,
	pub from: Option<String>,
}

impl fmt::Display for Independence {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let origin = self
			.from
			.as_ref()
			.map_or_default(|found| format!(" from {found}"));
		write!(f, "{}{origin}", self.date)
	}
}
