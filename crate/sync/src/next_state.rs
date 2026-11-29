extern crate alloc;

use alloc::collections::BTreeMap;

use anki::Collection;

use crate::error::Error;
use crate::progress_step::Outcome;
use crate::state::{Seen, State};
use crate::step::Applied;

pub(crate) fn next_state(
	collection: &dyn Collection,
	applied_list: Vec<(String, Applied)>,
	outcome_map: &BTreeMap<String, Outcome>,
) -> Result<State, Error> {
	let reread_list: Vec<u64> = applied_list
		.iter()
		.filter_map(|entry| reread_note(&entry.1, outcome_map.get(&entry.0)))
		.collect();
	let fresh: BTreeMap<u64, i64> = collection
		.notes_info(&reread_list)?
		.into_iter()
		.map(|note| (note.note_id, note.modified))
		.collect();
	let fresh_of = |note: u64| fresh.get(&note).copied().unwrap_or_default();
	let note = applied_list
		.into_iter()
		.map(|(id, applied)| {
			let outcome = outcome_map.get(&id);
			let modified = match applied {
				Applied::Reread(found) => fresh_of(found),
				Applied::Unchanged(kept) => outcome
					.filter(|touched| touched.touched)
					.map_or(kept, |touched| fresh_of(touched.note_id)),
			};
			let mastered = outcome.is_some_and(|known| known.mastered);
			(id, Seen { mastered, modified })
		})
		.collect();
	Ok(State { note })
}

fn reread_note(applied: &Applied, outcome: Option<&Outcome>) -> Option<u64> {
	match *applied {
		Applied::Reread(note) => Some(note),
		Applied::Unchanged(_) => outcome
			.filter(|known| known.touched)
			.map(|known| known.note_id),
	}
}
