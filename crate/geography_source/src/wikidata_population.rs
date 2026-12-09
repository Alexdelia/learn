extern crate alloc;

use alloc::collections::BTreeSet;

use crate::decimal::scaled;
use crate::wikidata_group::Group;

const YEAR_DIGIT: usize = 4;

pub(crate) struct PopulationPick {
	pub latest: Option<(u64, u16)>,
	pub tied: bool,
}

struct Statement<'binding> {
	count: u64,
	time: &'binding str,
	year: u16,
}

pub(crate) fn population_pick(group: &Group<'_>) -> PopulationPick {
	let statement_list: Vec<Statement<'_>> = group
		.pair_list("populationTime", "population")
		.into_iter()
		.filter_map(|(time, count)| {
			Some(Statement {
				count: scaled(count, 0)?,
				time,
				year: time
					.chars()
					.take(YEAR_DIGIT)
					.collect::<String>()
					.parse()
					.ok()?,
			})
		})
		.collect();
	let latest = statement_list
		.iter()
		.max_by(|left, right| (left.time, left.count).cmp(&(right.time, right.count)));
	let latest_count_set: BTreeSet<u64> = statement_list
		.iter()
		.filter(|statement| latest.is_some_and(|found| found.time == statement.time))
		.map(|statement| statement.count)
		.collect();
	PopulationPick {
		latest: latest.map(|found| (found.count, found.year)),
		tied: latest_count_set.len() > 1,
	}
}
