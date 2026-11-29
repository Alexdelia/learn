use core::fmt;

use crate::index::Entry;
use crate::item::Item;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Problem {
	BadTag(String),
	IdNotDir,
	ImageMissing,
	IndexMismatch(&'static str),
	Missing(&'static str),
	NoSource,
	NotInIndex,
}

impl fmt::Display for Problem {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::BadTag(tag) => write!(f, "tag \"{tag}\" is empty or contains whitespace"),
			Self::IdNotDir => f.write_str("id differs from its directory name"),
			Self::ImageMissing => f.write_str("image file is missing"),
			Self::IndexMismatch(field) => write!(f, "{field} differs from index.tsv"),
			Self::Missing(field) => write!(f, "{field} is missing"),
			Self::NoSource => f.write_str("no source"),
			Self::NotInIndex => f.write_str("id is not in index.tsv"),
		}
	}
}

#[must_use]
pub fn validate(item: &Item, dir_name: &str, index: &[Entry], image_present: bool) -> Vec<Problem> {
	let mut problem_list = missing_list(item);
	if item.id != dir_name {
		problem_list.push(Problem::IdNotDir);
	}
	match index.iter().find(|entry| entry.id == item.id) {
		Some(entry) => problem_list.extend(mismatch_list(item, entry)),
		None => problem_list.push(Problem::NotInIndex),
	}
	if !image_present {
		problem_list.push(Problem::ImageMissing);
	}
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
	[
		("id", &item.id),
		("name", &item.name),
		("hook", &item.hook),
		("image.file", &item.image.file),
		("image.caption", &item.image.caption),
		("image.source", &item.image.source),
		("image.author", &item.image.author),
		("image.license", &item.image.license),
	]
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
