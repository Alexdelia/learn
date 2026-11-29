use serde::Deserialize;

use crate::picture_kind::PictureKind;

pub const SLOT_LIST: [u8; 6] = [1, 2, 3, 4, 5, 6];

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Picture {
	#[serde(default)]
	pub author: String,
	#[serde(default)]
	pub caption: String,
	pub file: String,
	pub kind: PictureKind,
	#[serde(default)]
	pub license: String,
	pub slot: u8,
	#[serde(default)]
	pub source: String,
}
