extern crate alloc;

use alloc::collections::BTreeSet;

use crate::picture::{Picture, SLOT_LIST, picture_file_prefix};
use crate::picture_extension::JPEG_EXTENSION;
use crate::validate::Problem;

#[must_use]
pub fn picture_problem_list(picture_list: &[Picture], file_set: &BTreeSet<String>) -> Vec<Problem> {
	let mut seen = BTreeSet::new();
	let mut problem_list = Vec::new();
	for picture in picture_list {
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
		.strip_prefix(&picture_file_prefix(picture.slot))
		.is_some_and(is_standard_extension)
}

fn is_standard_extension(extension: &str) -> bool {
	!extension.is_empty()
		&& extension != JPEG_EXTENSION
		&& extension
			.chars()
			.all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit())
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
