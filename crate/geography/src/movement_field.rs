use html_text::html_from_text;

use crate::host_share::{HostShare, number_field_list};
use crate::item::Item;
use crate::kind::Kind;
use crate::line_field::line_field;
use crate::movement_source_field::movement_source_field_list;
use crate::movement_text::{conflict_line, government_line_list, host_share_line, referendum_line};

pub(crate) fn movement_field_list(item: &Item) -> Vec<(String, String)> {
	let (host_list, host_share_list) = movement_host_list(item);
	let [population, area] = number_field_list(host_share_list);
	let government = item
		.government
		.as_ref()
		.map_or_default(government_line_list);
	[
		("host_typed", html_from_text(&host_list.join(", "))),
		population,
		area,
		("host_share", line_field(&host_share_line_list(item))),
		("referendum", line_field(&referendum_line_list(item))),
		("conflict", line_field(&conflict_line_list(item))),
		("government", line_field(&government)),
	]
	.into_iter()
	.map(|(name, text)| (name.to_owned(), text))
	.chain(movement_source_field_list(item))
	.collect()
}

fn movement_host_list(item: &Item) -> (&[String], &[HostShare]) {
	if item.kind == Kind::Movement {
		(&item.host_list, &item.host_share_list)
	} else {
		(&[], &[])
	}
}

fn host_share_line_list(item: &Item) -> Vec<String> {
	item.host_share_list.iter().map(host_share_line).collect()
}

fn referendum_line_list(item: &Item) -> Vec<String> {
	item.referendum_list
		.iter()
		.flat_map(|referendum| [referendum_line(referendum), referendum.question.clone()])
		.collect()
}

fn conflict_line_list(item: &Item) -> Vec<String> {
	item.conflict_list.iter().map(conflict_line).collect()
}
