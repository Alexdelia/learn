use item::{Framing, PictureKind};

use crate::item::Item;
use crate::validate::Problem;

const SMALL_AREA_KM2: u64 = 30_000;

pub(crate) fn framing_problem_list(item: &Item) -> Vec<Problem> {
	item.picture_list
		.iter()
		.filter(|picture| picture.framing.is_some() && picture.kind != PictureKind::Map)
		.map(|picture| Problem::FramingOnNonMap(picture.slot))
		.chain(small_on_globe(item))
		.collect()
}

fn small_on_globe(item: &Item) -> Option<Problem> {
	let on_globe = item
		.picture_list
		.iter()
		.any(|picture| picture.kind == PictureKind::Map && picture.framing == Some(Framing::Globe));
	let area = item.area.as_ref()?.value.whole();
	(on_globe && area < SMALL_AREA_KM2).then_some(Problem::SmallOnGlobe { area })
}
