extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt;

use item::{PictureKind, file_extension, is_standard_extension, picture_problem_list};

use crate::item::Item;
use crate::kind::Kind;
use crate::validate_framing::framing_problem_list;
use crate::validate_language::language_problem_list;
use crate::validate_movement::movement_problem_list;
use crate::validate_movement_label::movement_label_problem_list;
use crate::validate_plain::{is_caption_not_needed, plain_problem_list};
use crate::validate_religion::religion_problem_list;
use crate::validate_slot::slot_problem_list;
use crate::validate_text::text_problem_list;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Problem {
	CommaInCapital,
	CommaInCurrency,
	CommaInHost,
	CommaInLanguage,
	CommaInScript,
	Duplicate(&'static str),
	FramingOnNonMap(u8),
	HostShareUnknownHost(String),
	IdNotDir,
	Missing(&'static str),
	MovementWithoutHost,
	NoSource(&'static str),
	OutlineFileMissing(String),
	OutlineFileNotPicture(String),
	Picture(item::Problem),
	Quote(&'static str),
	ShareOverHundred(&'static str),
	SmallOnGlobe { area: u64 },
	TerritoryWithoutController,
	TextOnPlain { field: &'static str, slot: u8 },
	WrongPictureKind { expected: PictureKind, slot: u8 },
	ZeroPopulation,
}

impl fmt::Display for Problem {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::CommaInCapital => f.write_str("capital city contains a comma"),
			Self::CommaInCurrency => f.write_str("currency name contains a comma"),
			Self::CommaInHost => f.write_str("host contains a comma"),
			Self::CommaInLanguage => f.write_str("language name contains a comma"),
			Self::CommaInScript => f.write_str("script contains a comma"),
			Self::Duplicate(field) => write!(f, "{field} lists the same entry twice"),
			Self::FramingOnNonMap(slot) => {
				write!(f, "picture {slot} is not a map and takes no framing")
			}
			Self::HostShareUnknownHost(host) => {
				write!(f, "host_share names {host}, which is not a host")
			}
			Self::IdNotDir => f.write_str("id differs from its directory name"),
			Self::Missing(field) => write!(f, "{field} is missing"),
			Self::MovementWithoutHost => f.write_str("movement has no host"),
			Self::NoSource(field) => write!(f, "{field} has no source"),
			Self::OutlineFileMissing(file) => write!(f, "outline file {file} is missing"),
			Self::OutlineFileNotPicture(file) => write!(
				f,
				"outline file {file} must end in .<ext>, ext lowercase, jpg for JPEG"
			),
			Self::Picture(problem) => write!(f, "{problem}"),
			Self::Quote(field) => write!(f, "{field} contains a double quote"),
			Self::ShareOverHundred(field) => write!(f, "{field} shares add up to over 100%"),
			Self::SmallOnGlobe { area } => write!(
				f,
				"{area} km2 is too small for a globe map, use an inset or region map"
			),
			Self::TerritoryWithoutController => f.write_str("territory has no controller"),
			Self::TextOnPlain { field, slot } => {
				write!(
					f,
					"picture {slot} is a flag, map or outline and takes no {field}"
				)
			}
			Self::WrongPictureKind { expected, slot } => {
				write!(f, "picture {slot} must be kind {expected}")
			}
			Self::ZeroPopulation => f.write_str("population is zero"),
		}
	}
}

#[must_use]
pub fn validate(item: &Item, dir_id: &str, file_set: &BTreeSet<String>) -> Vec<Problem> {
	let mut problem_list = missing_list(item);
	if item.id != dir_id {
		problem_list.push(Problem::IdNotDir);
	}
	problem_list.extend(source_list(item));
	problem_list.extend(language_problem_list(item));
	problem_list.extend(religion_problem_list(&item.religion_list));
	problem_list.extend(movement_problem_list(item));
	problem_list.extend(movement_label_problem_list(item));
	if item.kind == Kind::Movement && item.host_list.is_empty() {
		problem_list.push(Problem::MovementWithoutHost);
	}
	if item.kind == Kind::Territory && item.controller.is_none() {
		problem_list.push(Problem::TerritoryWithoutController);
	}
	if item
		.population
		.as_ref()
		.is_some_and(|dated| dated.value == 0)
	{
		problem_list.push(Problem::ZeroPopulation);
	}
	problem_list.extend(
		picture_problem_list(&item.picture_list, file_set)
			.into_iter()
			.filter(|problem| !is_caption_not_needed(item, problem))
			.map(Problem::Picture),
	);
	problem_list.extend(outline_problem_list(item, file_set));
	problem_list.extend(slot_problem_list(item));
	problem_list.extend(plain_problem_list(item));
	problem_list.extend(framing_problem_list(item));
	problem_list.extend(text_problem_list(item));
	problem_list
}

fn missing_list(item: &Item) -> Vec<Problem> {
	let wikipedia = item
		.wikipedia
		.as_deref()
		.map(|title| ("wikipedia", title.trim()));
	[
		("id", item.id.as_str()),
		("name.official", item.name.official.as_str()),
	]
	.into_iter()
	.chain(wikipedia)
	.filter(|&(_, value)| value.is_empty())
	.map(|(field, _)| Problem::Missing(field))
	.collect()
}

fn source_list(item: &Item) -> Vec<Problem> {
	let population = item
		.population
		.as_ref()
		.map(|dated| ("population", &dated.source));
	let area = item.area.as_ref().map(|dated| ("area", &dated.source));
	let recognition = item
		.recognition
		.as_ref()
		.map(|recognition| ("recognition.count", &recognition.count.source));
	let code = item.code.as_ref().map(|code| ("code", &code.source));
	let outline = item
		.outline
		.as_ref()
		.map(|outline| ("outline", &outline.source));
	population
		.into_iter()
		.chain(area)
		.chain(recognition)
		.chain(code)
		.chain(outline)
		.filter(|&(_, source)| source.is_empty())
		.map(|(field, _)| Problem::NoSource(field))
		.collect()
}

fn outline_problem_list(item: &Item, file_set: &BTreeSet<String>) -> Vec<Problem> {
	item.outline
		.iter()
		.flat_map(|outline| {
			let file = &outline.file;
			[
				(!file_set.contains(file)).then(|| Problem::OutlineFileMissing(file.clone())),
				(!is_standard_extension(file_extension(file)))
					.then(|| Problem::OutlineFileNotPicture(file.clone())),
			]
		})
		.flatten()
		.collect()
}
