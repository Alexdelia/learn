use item::PictureKind;

use crate::item::Item;
use crate::picture_slot::{FLAG_SLOT, MAP_SLOT};
use crate::validate::Problem;

const SLOT_KIND_LIST: [(u8, PictureKind); 2] =
	[(FLAG_SLOT, PictureKind::Flag), (MAP_SLOT, PictureKind::Map)];

pub(crate) fn slot_problem_list(item: &Item) -> Vec<Problem> {
	item.picture_list
		.iter()
		.filter_map(|picture| {
			SLOT_KIND_LIST
				.iter()
				.find(|&&(slot, expected)| slot == picture.slot && expected != picture.kind)
				.map(|&(slot, expected)| Problem::WrongPictureKind { expected, slot })
		})
		.collect()
}
