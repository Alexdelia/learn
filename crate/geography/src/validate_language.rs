extern crate alloc;

use alloc::collections::BTreeSet;

use crate::item::Item;
use crate::language::Language;
use crate::validate::Problem;

pub(crate) fn language_problem_list(item: &Item) -> Vec<Problem> {
	let language = &item.language;
	[
		(
			Problem::NoSource("language"),
			has_legal_status(language) && language.source.is_empty(),
		),
		(
			Problem::NoSource("language.spoken"),
			language
				.spoken_list
				.iter()
				.any(|spoken| spoken.source.is_empty()),
		),
		(
			Problem::Duplicate("language.spoken"),
			has_duplicate_spoken(language),
		),
	]
	.into_iter()
	.filter(|&(_, is_found)| is_found)
	.map(|(problem, _)| problem)
	.collect()
}

const fn has_legal_status(language: &Language) -> bool {
	!(language.official_list.is_empty() && language.minority_list.is_empty())
}

fn has_duplicate_spoken(language: &Language) -> bool {
	let name_set: BTreeSet<&str> = language
		.spoken_list
		.iter()
		.map(|spoken| spoken.name.as_str())
		.collect();
	name_set.len() < language.spoken_list.len()
}
