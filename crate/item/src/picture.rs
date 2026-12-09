use core::ops::RangeInclusive;

use serde::Deserialize;

use crate::framing::Framing;
use crate::picture_kind::PictureKind;

pub const SLOT_LIST: [u8; 6] = [1, 2, 3, 4, 5, 6];

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Picture {
	#[serde(default)]
	pub author: String,
	#[serde(default)]
	pub caption: String,
	#[serde(default)]
	pub description: String,
	pub file: String,
	pub framing: Option<Framing>,
	pub kind: PictureKind,
	#[serde(default)]
	pub license: String,
	pub slot: u8,
	#[serde(default)]
	pub source: String,
}

#[must_use]
pub fn picture_file_prefix(slot: u8) -> String {
	format!("picture-{slot}.")
}

#[must_use]
pub fn slot_range() -> RangeInclusive<u8> {
	let first = SLOT_LIST.iter().min().copied().unwrap_or_default();
	let last = SLOT_LIST.iter().max().copied().unwrap_or_default();
	first..=last
}
