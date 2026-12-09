extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt;

use item::{PictureKind, picture_problem_list};

use crate::item::Item;
use crate::kind::Kind;
use crate::validate_slot::slot_problem_list;
use crate::validate_text::text_problem_list;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Problem {
	CommaInCapital,
	IdNotDir,
	Missing(&'static str),
	MovementWithoutHost,
	NoSource(&'static str),
	Picture(item::Problem),
	Quote(&'static str),
	TerritoryWithoutController,
	WrongPictureKind { expected: PictureKind, slot: u8 },
	ZeroPopulation,
}

impl fmt::Display for Problem {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::CommaInCapital => f.write_str("capital city contains a comma"),
			Self::IdNotDir => f.write_str("id differs from its directory name"),
			Self::Missing(field) => write!(f, "{field} is missing"),
			Self::MovementWithoutHost => f.write_str("movement has no host"),
			Self::NoSource(field) => write!(f, "{field} has no source"),
			Self::Picture(problem) => write!(f, "{problem}"),
			Self::Quote(field) => write!(f, "{field} contains a double quote"),
			Self::TerritoryWithoutController => f.write_str("territory has no controller"),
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
			.map(Problem::Picture),
	);
	problem_list.extend(slot_problem_list(item));
	problem_list.extend(text_problem_list(item));
	problem_list
}

fn missing_list(item: &Item) -> Vec<Problem> {
	[("id", &item.id), ("name.official", &item.name.official)]
		.into_iter()
		.filter(|&(_, value)| value.is_empty())
		.map(|(field, _)| Problem::Missing(field))
		.collect()
}

fn source_list(item: &Item) -> Vec<Problem> {
	let population = item
		.population
		.as_ref()
		.map(|dated| ("population", &dated.source));
	let recognition = item
		.recognition
		.as_ref()
		.map(|recognition| ("recognition.count", &recognition.count.source));
	population
		.into_iter()
		.chain(recognition)
		.filter(|&(_, source)| source.is_empty())
		.map(|(field, _)| Problem::NoSource(field))
		.collect()
}
