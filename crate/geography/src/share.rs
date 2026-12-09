use core::fmt;

use serde::Deserialize;

use crate::tenth::Tenth;

pub(crate) const WHOLE: u16 = 1_000;
const HALF_PERCENT: u16 = 5;
const TENTH_PER_PERCENT: u16 = 10;
const OVER_HUNDRED_MESSAGE: &str = "share is over 100%";

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(try_from = "Tenth")]
pub struct Share(u16);

impl Share {
	#[must_use]
	pub(crate) const fn from_tenth(tenth: u16) -> Self {
		Self(tenth)
	}

	#[must_use]
	pub(crate) const fn tenth(self) -> u16 {
		self.0
	}

	#[must_use]
	pub(crate) fn whole_percent(self) -> u16 {
		self.0
			.saturating_add(HALF_PERCENT)
			.checked_div(TENTH_PER_PERCENT)
			.unwrap_or_default()
	}
}

impl TryFrom<Tenth> for Share {
	type Error = &'static str;

	fn try_from(tenth: Tenth) -> Result<Self, Self::Error> {
		u16::try_from(tenth.0)
			.ok()
			.filter(|&value| value <= WHOLE)
			.map(Self)
			.ok_or(OVER_HUNDRED_MESSAGE)
	}
}

impl fmt::Display for Share {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}%", Tenth(u64::from(self.0)))
	}
}
