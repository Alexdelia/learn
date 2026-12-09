use crate::distinct::distinct;
use crate::item::Item;
use crate::line_field::line_field;

pub(crate) fn movement_source_field_list(item: &Item) -> [(String, String); 4] {
	[
		(
			"host_share_source",
			source_field(
				item.host_share_list
					.iter()
					.map(|found| found.source.as_str()),
			),
		),
		(
			"referendum_source",
			source_field(
				item.referendum_list
					.iter()
					.map(|found| found.source.as_str()),
			),
		),
		(
			"conflict_source",
			source_field(item.conflict_list.iter().map(|found| found.source.as_str())),
		),
		(
			"government_source",
			source_field(item.government.iter().map(|found| found.source.as_str())),
		),
	]
	.map(|(name, text)| (name.to_owned(), text))
}

fn source_field<'text, L>(source_list: L) -> String
where
	L: IntoIterator<Item = &'text str>,
{
	let kept_list: Vec<String> = distinct(source_list)
		.into_iter()
		.filter(|source| !source.is_empty())
		.map(str::to_owned)
		.collect();
	line_field(&kept_list)
}
