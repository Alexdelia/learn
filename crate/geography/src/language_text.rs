use core::iter;

use html_text::html_from_text;

use crate::distinct::distinct;
use crate::language::Language;
use crate::line_field::line_field;
use crate::share::Share;
use crate::spoken_language::SpokenLanguage;

const TYPED_SPOKEN_SHARE: Share = Share::from_tenth(100);
const STATUS_SEPARATOR: &str = " \u{b7} ";

#[must_use]
pub(crate) fn typed(language: &Language) -> String {
	typed_name_list(language).join(", ")
}

#[must_use]
pub(crate) fn line_list(language: &Language) -> Vec<String> {
	let spoken_name_list = language
		.spoken_list
		.iter()
		.map(|spoken| spoken.name.as_str());
	let second_name_list = language.second_list.iter().map(String::as_str);
	distinct(
		typed_name_list(language)
			.into_iter()
			.chain(spoken_name_list)
			.chain(second_name_list),
	)
	.into_iter()
	.map(|name| line(language, name))
	.collect()
}

#[must_use]
pub(crate) fn field_list(language: &Language) -> [(&'static str, String); 3] {
	[
		("language", line_field(&line_list(language))),
		("language_typed", html_from_text(&typed(language))),
		("language_source", line_field(&source_list(language))),
	]
}

fn typed_name_list(language: &Language) -> Vec<&str> {
	let common_spoken_list = language
		.spoken_list
		.iter()
		.filter(|spoken| spoken.share >= TYPED_SPOKEN_SHARE)
		.map(|spoken| spoken.name.as_str());
	distinct(
		language
			.official_list
			.iter()
			.map(String::as_str)
			.chain(common_spoken_list)
			.chain(language.minority_list.iter().map(String::as_str)),
	)
}

fn line(language: &Language, name: &str) -> String {
	let head = language
		.spoken_list
		.iter()
		.find(|spoken| spoken.name == name)
		.map_or_else(|| name.to_owned(), spoken_head);
	iter::once(head)
		.chain(status_list(language, name).into_iter().map(str::to_owned))
		.collect::<Vec<String>>()
		.join(STATUS_SEPARATOR)
}

fn spoken_head(spoken: &SpokenLanguage) -> String {
	format!("{} {} ({})", spoken.name, spoken.share, spoken.year)
}

fn status_list(language: &Language, name: &str) -> Vec<&'static str> {
	[
		("official", &language.official_list),
		("minority", &language.minority_list),
		("second", &language.second_list),
	]
	.into_iter()
	.filter(|&(_, name_list)| name_list.iter().any(|found| found == name))
	.map(|(status, _)| status)
	.collect()
}

fn source_list(language: &Language) -> Vec<String> {
	let spoken_source_list = language
		.spoken_list
		.iter()
		.map(|spoken| spoken.source.as_str());
	distinct(iter::once(language.source.as_str()).chain(spoken_source_list))
		.into_iter()
		.filter(|source| !source.is_empty())
		.map(str::to_owned)
		.collect()
}
