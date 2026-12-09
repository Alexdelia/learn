use core::fmt;

use item::{Framing, PictureKind};

use crate::item::Item;

pub const SMALL_AREA_KM2: u64 = 30_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Warning {
	MapWithoutFraming,
	SmallOnGlobe { area: u64 },
}

impl fmt::Display for Warning {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match *self {
			Self::MapWithoutFraming => f.write_str("map has no framing"),
			Self::SmallOnGlobe { area } => {
				write!(f, "{area} km2 is too small for a globe map, use an inset")
			}
		}
	}
}

#[must_use]
pub fn warning_list(item: &Item) -> Vec<Warning> {
	let framing_list: Vec<Option<Framing>> = item
		.picture_list
		.iter()
		.filter(|picture| picture.kind == PictureKind::Map)
		.map(|picture| picture.framing)
		.collect();
	let mut warning_list = Vec::new();
	if framing_list.contains(&None) {
		warning_list.push(Warning::MapWithoutFraming);
	}
	if framing_list.contains(&Some(Framing::Globe)) {
		warning_list.extend(small_on_globe(item));
	}
	warning_list
}

fn small_on_globe(item: &Item) -> Option<Warning> {
	let area = item.area.as_ref()?.value.whole();
	(area < SMALL_AREA_KM2).then_some(Warning::SmallOnGlobe { area })
}
