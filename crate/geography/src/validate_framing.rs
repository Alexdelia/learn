use item::PictureKind;

use crate::item::Item;
use crate::validate::Problem;

pub(crate) fn framing_problem_list(item: &Item) -> Vec<Problem> {
	item.picture_list
		.iter()
		.filter(|picture| picture.framing.is_some() && picture.kind != PictureKind::Map)
		.map(|picture| Problem::FramingOnNonMap(picture.slot))
		.collect()
}
