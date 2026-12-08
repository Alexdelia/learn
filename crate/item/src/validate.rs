extern crate alloc;

use alloc::collections::BTreeSet;
use core::{fmt, iter};

use crate::index::Entry;
use crate::item::Item;
use crate::name_in_text::name_in_text;
use crate::picture::slot_range;
use crate::picture_problem::picture_problem_list;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Problem {
	BadTag(String),
	DuplicateSlot(u8),
	FileNotSlot(u8),
	IdNotDir,
	IndexMismatch(&'static str),
	InlinePictureArray,
	Missing(&'static str),
	NameGiven(String),
	NoSource,
	NotInIndex,
	PictureFieldMissing { field: &'static str, slot: u8 },
	PictureMissing(u8),
	SlotOutOfRange(u8),
}

impl fmt::Display for Problem {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::BadTag(tag) => write!(f, "tag \"{tag}\" is empty or contains whitespace"),
			Self::DuplicateSlot(slot) => write!(f, "picture slot {slot} is used twice"),
			Self::FileNotSlot(slot) => {
				write!(
					f,
					"picture {slot} file must be named picture-{slot}.<ext>, ext lowercase, jpg for JPEG"
				)
			}
			Self::IdNotDir => f.write_str("id differs from its directory name"),
			Self::IndexMismatch(field) => write!(f, "{field} differs from index.tsv"),
			Self::InlinePictureArray => {
				f.write_str("picture must be written as [[picture]] tables")
			}
			Self::Missing(field) => write!(f, "{field} is missing"),
			Self::NameGiven(place) => write!(f, "{place} contains the item name"),
			Self::NoSource => f.write_str("no source"),
			Self::NotInIndex => f.write_str("id is not in index.tsv"),
			Self::PictureFieldMissing { field, slot } => {
				write!(f, "picture {slot} {field} is missing")
			}
			Self::PictureMissing(slot) => write!(f, "picture {slot} file is missing"),
			Self::SlotOutOfRange(slot) => {
				let range = slot_range();
				write!(
					f,
					"picture slot {slot} is not in {}..{}",
					range.start(),
					range.end()
				)
			}
		}
	}
}

#[must_use]
pub fn validate(
	item: &Item,
	dir_name: &str,
	index: &[Entry],
	file_set: &BTreeSet<String>,
) -> Vec<Problem> {
	let mut problem_list = missing_list(item);
	if item.id != dir_name {
		problem_list.push(Problem::IdNotDir);
	}
	match index.iter().find(|entry| entry.id == item.id) {
		Some(entry) => problem_list.extend(mismatch_list(item, entry)),
		None => problem_list.push(Problem::NotInIndex),
	}
	problem_list.extend(picture_problem_list(&item.picture_list, file_set));
	problem_list.extend(name_given_list(item));
	if item.sources.is_empty() {
		problem_list.push(Problem::NoSource);
	}
	problem_list.extend(
		item.tags
			.iter()
			.filter(|tag| tag.is_empty() || tag.contains(char::is_whitespace))
			.map(|tag| Problem::BadTag(tag.clone())),
	);
	problem_list
}

fn missing_list(item: &Item) -> Vec<Problem> {
	[("id", &item.id), ("name", &item.name), ("hook", &item.hook)]
		.into_iter()
		.filter(|&(_, value)| value.is_empty())
		.map(|(field, _)| Problem::Missing(field))
		.collect()
}

fn mismatch_list(item: &Item, entry: &Entry) -> Vec<Problem> {
	[
		("kind", item.kind != entry.kind),
		(
			"symbol",
			item.symbol.is_some() && item.symbol != entry.symbol,
		),
		(
			"number",
			item.number.is_some() && item.number != entry.number,
		),
	]
	.into_iter()
	.filter(|&(_, differs)| differs)
	.map(|(field, _)| Problem::IndexMismatch(field))
	.collect()
}

fn name_given_list(item: &Item) -> Vec<Problem> {
	let given_list = given_name_list(item);
	let caption_list = item.picture_list.iter().map(|picture| {
		(
			format!("picture {} caption", picture.slot),
			&picture.caption,
		)
	});
	iter::once(("hook".to_owned(), &item.hook))
		.chain(caption_list)
		.filter(|&(_, text)| given_list.iter().any(|name| name_in_text(name, text)))
		.map(|(place, _)| Problem::NameGiven(place))
		.collect()
}

fn given_name_list(item: &Item) -> Vec<&str> {
	iter::once(item.name.as_str())
		.chain(
			item.name_variant
				.iter()
				.flat_map(|variant| variant.split(','))
				.map(str::trim),
		)
		.collect()
}
