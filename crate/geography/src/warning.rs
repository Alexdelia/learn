use core::fmt;

use item::PictureKind;

use crate::item::Item;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Warning {
	MapWithoutFraming,
}

impl fmt::Display for Warning {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match *self {
			Self::MapWithoutFraming => f.write_str("map has no framing"),
		}
	}
}

#[must_use]
pub fn warning_list(item: &Item) -> Vec<Warning> {
	item.picture_list
		.iter()
		.any(|picture| picture.kind == PictureKind::Map && picture.framing.is_none())
		.then_some(Warning::MapWithoutFraming)
		.into_iter()
		.collect()
}
