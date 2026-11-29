extern crate alloc;

use alloc::collections::BTreeSet;

use crate::item::Item;
use crate::picture::{Picture, SLOT_LIST};
use crate::validate::Problem;

pub(crate) fn picture_problem_list(item: &Item, file_set: &BTreeSet<String>) -> Vec<Problem> {
	let mut seen = BTreeSet::new();
	let mut problem_list = Vec::new();
	for picture in &item.picture_list {
		let slot = picture.slot;
		if !SLOT_LIST.contains(&slot) {
			problem_list.push(Problem::SlotOutOfRange(slot));
		}
		if !seen.insert(slot) {
			problem_list.push(Problem::DuplicateSlot(slot));
		}
		if !is_named_by_slot(picture) {
			problem_list.push(Problem::FileNotSlot(slot));
		}
		if !file_set.contains(&picture.file) {
			problem_list.push(Problem::PictureMissing(slot));
		}
		problem_list.extend(missing_field_list(picture));
	}
	problem_list
}

fn is_named_by_slot(picture: &Picture) -> bool {
	picture
		.file
		.strip_prefix(&format!("picture-{}.", picture.slot))
		.is_some_and(|extension| {
			!extension.is_empty()
				&& extension
					.chars()
					.all(|letter| letter.is_ascii_alphanumeric())
		})
}

fn missing_field_list(picture: &Picture) -> Vec<Problem> {
	[
		("caption", &picture.caption),
		("source", &picture.source),
		("author", &picture.author),
		("license", &picture.license),
	]
	.into_iter()
	.filter(|&(_, value)| value.is_empty())
	.map(|(field, _)| Problem::PictureFieldMissing {
		field,
		slot: picture.slot,
	})
	.collect()
}
