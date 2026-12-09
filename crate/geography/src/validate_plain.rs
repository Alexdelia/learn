use item::{Picture, Problem as PictureProblem};

use crate::item::Item;
use crate::plain_kind::is_plain;
use crate::validate::Problem;

pub(crate) fn plain_problem_list(item: &Item) -> Vec<Problem> {
	item.picture_list
		.iter()
		.filter(|picture| is_plain(picture.kind))
		.flat_map(text_problem)
		.collect()
}

fn text_problem(picture: &Picture) -> Vec<Problem> {
	[
		("caption", &picture.caption),
		("description", &picture.description),
	]
	.into_iter()
	.filter(|&(_, text)| !text.is_empty())
	.map(|(field, _)| Problem::TextOnPlain {
		field,
		slot: picture.slot,
	})
	.collect()
}

pub(crate) fn is_caption_not_needed(item: &Item, problem: &PictureProblem) -> bool {
	let PictureProblem::PictureFieldMissing {
		field: "caption",
		slot,
	} = *problem
	else {
		return false;
	};
	item.picture_list
		.iter()
		.any(|picture| picture.slot == slot && is_plain(picture.kind))
}
