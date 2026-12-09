use crate::item::Item;
use crate::validate::Problem;

pub(crate) fn movement_problem_list(item: &Item) -> Vec<Problem> {
	unknown_host_list(item)
		.chain(no_source_list(item))
		.collect()
}

fn unknown_host_list(item: &Item) -> impl Iterator<Item = Problem> {
	item.host_share_list
		.iter()
		.filter(|host_share| !item.host_list.contains(&host_share.host))
		.map(|host_share| Problem::HostShareUnknownHost(host_share.host.clone()))
}

fn no_source_list(item: &Item) -> impl Iterator<Item = Problem> {
	[
		(
			"host_share",
			item.host_share_list
				.iter()
				.any(|host_share| host_share.source.is_empty()),
		),
		(
			"referendum",
			item.referendum_list
				.iter()
				.any(|referendum| referendum.source.is_empty()),
		),
		(
			"conflict",
			item.conflict_list
				.iter()
				.any(|conflict| conflict.source.is_empty()),
		),
		(
			"government",
			item.government
				.as_ref()
				.is_some_and(|government| government.source.is_empty()),
		),
	]
	.into_iter()
	.filter(|&(_, is_found)| is_found)
	.map(|(table, _)| Problem::NoSource(table))
}
