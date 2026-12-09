extern crate alloc;

use alloc::collections::BTreeSet;

use crate::religion::Religion;
use crate::religion_group::ReligionGroup;
use crate::share::WHOLE;
use crate::validate::Problem;

pub(crate) fn religion_problem_list(religion_list: &[Religion]) -> Vec<Problem> {
	[
		(
			Problem::NoSource("religion"),
			religion_list
				.iter()
				.any(|religion| religion.source.is_empty()),
		),
		(
			Problem::Duplicate("religion.group"),
			has_duplicate_group(religion_list),
		),
		(
			Problem::ShareOverHundred("religion"),
			is_over_hundred(religion_list),
		),
	]
	.into_iter()
	.filter(|&(_, is_found)| is_found)
	.map(|(problem, _)| problem)
	.collect()
}

fn has_duplicate_group(religion_list: &[Religion]) -> bool {
	let group_set: BTreeSet<ReligionGroup> = religion_list
		.iter()
		.map(|religion| religion.group)
		.collect();
	group_set.len() < religion_list.len()
}

fn is_over_hundred(religion_list: &[Religion]) -> bool {
	let total = religion_list.iter().fold(0_u32, |sum, religion| {
		sum.saturating_add(u32::from(religion.share.tenth()))
	});
	total > u32::from(WHOLE)
}
