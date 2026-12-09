use core::fmt;
use core::str::FromStr;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PictureKind {
	Event,
	Flag,
	Landmark,
	Map,
	Namesake,
	Nature,
	Outline,
	Person,
	Pure,
	Use,
}

impl fmt::Display for PictureKind {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match *self {
			Self::Event => "event",
			Self::Flag => "flag",
			Self::Landmark => "landmark",
			Self::Map => "map",
			Self::Namesake => "namesake",
			Self::Nature => "nature",
			Self::Outline => "outline",
			Self::Person => "person",
			Self::Pure => "pure",
			Self::Use => "use",
		})
	}
}

impl FromStr for PictureKind {
	type Err = String;

	fn from_str(text: &str) -> Result<Self, Self::Err> {
		match text {
			"event" => Ok(Self::Event),
			"flag" => Ok(Self::Flag),
			"landmark" => Ok(Self::Landmark),
			"map" => Ok(Self::Map),
			"namesake" => Ok(Self::Namesake),
			"nature" => Ok(Self::Nature),
			"outline" => Ok(Self::Outline),
			"person" => Ok(Self::Person),
			"pure" => Ok(Self::Pure),
			"use" => Ok(Self::Use),
			_ => Err(format!("unknown picture kind {text}")),
		}
	}
}
