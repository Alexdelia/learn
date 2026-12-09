use crate::distinct::distinct;
use crate::item::Item;
use crate::validate::Problem;

pub(crate) fn movement_label_problem_list(item: &Item) -> Vec<Problem> {
	let empty_list = label_list(item)
		.into_iter()
		.filter(|&(_, label)| label.is_empty())
		.map(|(field, _)| field)
		.chain(sideless_list(item));
	distinct(empty_list)
		.into_iter()
		.map(Problem::Missing)
		.collect()
}

fn label_list(item: &Item) -> Vec<(&'static str, &str)> {
	let referendum = item.referendum_list.iter().flat_map(|referendum| {
		[
			("referendum.date", referendum.date.as_str()),
			("referendum.question", referendum.question.as_str()),
		]
	});
	let conflict = item.conflict_list.iter().flat_map(|conflict| {
		[
			("conflict.start", conflict.start.as_str()),
			("conflict.outcome", conflict.outcome.as_str()),
		]
		.into_iter()
		.chain(tagged("conflict.side", &conflict.side_list))
	});
	let government = item.government.iter().flat_map(|government| {
		[
			("government.name", government.name.as_str()),
			("government.since", government.since.as_str()),
		]
		.into_iter()
		.chain(tagged("government.control", &government.control_list))
	});
	referendum.chain(conflict).chain(government).collect()
}

fn sideless_list(item: &Item) -> impl Iterator<Item = &'static str> {
	item.conflict_list
		.iter()
		.filter(|conflict| conflict.side_list.is_empty())
		.map(|_| "conflict.side")
}

fn tagged<'text>(
	field: &'static str,
	text_list: &'text [String],
) -> impl Iterator<Item = (&'static str, &'text str)> {
	text_list.iter().map(move |text| (field, text.as_str()))
}
