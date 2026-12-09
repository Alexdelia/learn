use core::fmt;

use serde::Deserialize;
use serde::de::{self, Deserializer, Unexpected, Visitor};

const TENTH_PER_UNIT: u64 = 10;
const DECIMAL_POINT: char = '.';
const MAX_DECIMAL_COUNT: usize = 1;
const TWO_DECIMAL_MESSAGE: &str = "number has more than 1 decimal";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Tenth(pub u64);

impl Tenth {
	#[must_use]
	pub(crate) fn decimal(self) -> u64 {
		self.0.checked_rem(TENTH_PER_UNIT).unwrap_or_default()
	}

	#[must_use]
	pub(crate) fn whole(self) -> u64 {
		self.0.checked_div(TENTH_PER_UNIT).unwrap_or_default()
	}
}

impl fmt::Display for Tenth {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}.{}", self.whole(), self.decimal())
	}
}

impl<'de> Deserialize<'de> for Tenth {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		deserializer.deserialize_any(TenthVisitor)
	}
}

struct TenthVisitor;

impl Visitor<'_> for TenthVisitor {
	type Value = Tenth;

	fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		formatter.write_str("a non-negative number with at most 1 decimal")
	}

	fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
	where
		E: de::Error,
	{
		let text = v.to_string();
		let (whole, decimal) = text.split_once(DECIMAL_POINT).unwrap_or((&text, "0"));
		if decimal.len() > MAX_DECIMAL_COUNT {
			return Err(E::custom(TWO_DECIMAL_MESSAGE));
		}
		in_tenth(whole, decimal)
			.map(Tenth)
			.ok_or_else(|| E::invalid_value(Unexpected::Float(v), &self))
	}

	fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
	where
		E: de::Error,
	{
		u64::try_from(v)
			.ok()
			.and_then(|whole| whole.checked_mul(TENTH_PER_UNIT))
			.map(Tenth)
			.ok_or_else(|| E::invalid_value(Unexpected::Signed(v), &self))
	}
}

fn in_tenth(whole: &str, decimal: &str) -> Option<u64> {
	format!("{whole}{decimal}").parse().ok()
}
