use core::fmt;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum CapitalRole {
	#[serde(rename = "executive")]
	Executive,
	#[serde(rename = "judicial")]
	Judicial,
	#[serde(rename = "legislative")]
	Legislative,
	#[serde(rename = "official")]
	Official,
	#[serde(rename = "seat of government")]
	SeatOfGovernment,
}

impl fmt::Display for CapitalRole {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match *self {
			Self::Executive => "executive",
			Self::Judicial => "judicial",
			Self::Legislative => "legislative",
			Self::Official => "official",
			Self::SeatOfGovernment => "seat of government",
		})
	}
}
