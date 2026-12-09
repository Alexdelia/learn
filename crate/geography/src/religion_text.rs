use html_text::html_from_text;

use crate::distinct::distinct;
use crate::line_field::line_field;
use crate::religion::Religion;
use crate::share::Share;

const TYPED_SHARE: Share = Share::from_tenth(150);

#[must_use]
pub(crate) fn typed(religion_list: &[Religion]) -> String {
	religion_list
		.iter()
		.filter(|religion| is_typed(religion))
		.map(|religion| religion.group.to_string())
		.collect::<Vec<String>>()
		.join(", ")
}

#[must_use]
pub(crate) fn line_list(religion_list: &[Religion]) -> Vec<String> {
	let (typed_list, rest_list): (Vec<&Religion>, Vec<&Religion>) = religion_list
		.iter()
		.partition(|religion| is_typed(religion));
	typed_list.into_iter().chain(rest_list).map(line).collect()
}

#[must_use]
pub(crate) fn field_list(religion_list: &[Religion]) -> [(&'static str, String); 3] {
	[
		("religion", line_field(&line_list(religion_list))),
		("religion_typed", html_from_text(&typed(religion_list))),
		("religion_source", line_field(&source_list(religion_list))),
	]
}

fn is_typed(religion: &Religion) -> bool {
	religion.share >= TYPED_SHARE
}

fn line(religion: &Religion) -> String {
	format!("{} {} ({})", religion.group, religion.share, religion.year)
}

fn source_list(religion_list: &[Religion]) -> Vec<String> {
	distinct(
		religion_list
			.iter()
			.map(|religion| religion.source.as_str()),
	)
	.into_iter()
	.filter(|source| !source.is_empty())
	.map(str::to_owned)
	.collect()
}
