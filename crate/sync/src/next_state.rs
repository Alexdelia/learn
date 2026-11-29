extern crate alloc;

use alloc::collections::BTreeMap;

use crate::load::Loaded;
use crate::progress_step::Outcome;
use crate::state::{Seen, State};

pub(crate) fn next_state(
	loaded_list: &[Loaded],
	applied: &BTreeMap<String, i64>,
	outcome_map: &BTreeMap<String, Outcome>,
	previous: &State,
) -> State {
	let note = loaded_list
		.iter()
		.filter_map(|loaded| {
			let id = &loaded.item.id;
			let seen = applied.get(id).map_or_else(
				|| previous.note.get(id).copied(),
				|&recorded| {
					Some(applied_seen(
						recorded,
						outcome_map.get(id),
						previous.note.get(id),
					))
				},
			);
			seen.map(|found| (id.clone(), found))
		})
		.collect();
	State { note }
}

fn applied_seen(recorded: i64, outcome: Option<&Outcome>, previous: Option<&Seen>) -> Seen {
	Seen {
		mastered: outcome.map_or_else(
			|| previous.is_some_and(|seen| seen.mastered),
			|known| known.mastered,
		),
		modified: outcome.and_then(|known| known.modified).unwrap_or(recorded),
	}
}
