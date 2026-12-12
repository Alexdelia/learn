extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use clock::Clock;

use crate::emptied_slot::emptied_slot_list;
use crate::error::Error;
use crate::held::is_held;
use crate::item_outcome::ItemOutcome;
use crate::load::Loaded;
use crate::next_state::next_state;
use crate::note_by_id::note_by_id;
use crate::order_step::order_new_card;
use crate::progress_step::{Outcome, review_all};
use crate::report::{Flagged, Report};
use crate::state::{State, save_state};
use crate::step::apply;
use crate::subject_scope::Scope;
use crate::unknown_note_step::handle_unknown_note;

pub(crate) fn sync_subject(
	clock: &dyn Clock,
	scope: &Scope<'_>,
	note_map: &BTreeMap<String, NoteInfo>,
	report: &mut Report,
) -> Result<(), Error> {
	let unknown = handle_unknown_note(
		&scope.context,
		note_map,
		&scope.loaded_list,
		&scope.previous,
		report,
	);
	let mut applied = BTreeMap::new();
	let finished = unknown
		.outcome
		.and_then(|()| apply_all(scope, note_map, report, &mut applied))
		.and_then(|()| review_order_and_flag_emptied(clock, scope, &applied, report));
	let unreviewed = BTreeMap::new();
	let outcome_map = finished.as_ref().unwrap_or(&unreviewed);
	let mut state = next_state(&scope.loaded_list, &applied, outcome_map, &scope.previous);
	state.note.extend(unknown.seen);
	save_unless_unused(scope, &state)?;
	finished.map(drop)
}

fn save_unless_unused(scope: &Scope<'_>, state: &State) -> Result<(), Error> {
	if scope.previous.note.is_empty() && state.note.is_empty() {
		return Ok(());
	}
	save_state(scope.context.store, state)
}

fn apply_all(
	scope: &Scope<'_>,
	note_map: &BTreeMap<String, NoteInfo>,
	report: &mut Report,
	applied: &mut BTreeMap<String, ItemOutcome>,
) -> Result<(), Error> {
	for loaded in &scope.loaded_list {
		let id = &loaded.view.id;
		let seen = scope.previous.note.get(id);
		if is_held(loaded, note_map, seen) {
			report.held.push(id.clone());
			continue;
		}
		let outcome = apply(&scope.context, loaded, note_map.get(id), seen, report)?;
		applied.extend([(id.clone(), outcome)]);
	}
	Ok(())
}

fn review_order_and_flag_emptied(
	clock: &dyn Clock,
	scope: &Scope<'_>,
	applied: &BTreeMap<String, ItemOutcome>,
	report: &mut Report,
) -> Result<BTreeMap<String, Outcome>, Error> {
	let context = &scope.context;
	let loaded_list = kept_list(&scope.loaded_list, applied);
	let note_map = note_by_id(context.collection, &context.name)?;
	let outcome_map = review_all(
		context,
		&loaded_list,
		&note_map,
		&scope.previous,
		&clock.now(),
	)?;
	order_new_card(
		context.collection,
		context.subject,
		context.store,
		&loaded_list,
		&outcome_map,
	)?;
	report.emptied.extend(emptied_slot_list(
		&note_map,
		&outcome_map,
		context.subject.card_list(),
	));
	report.flagged.extend(flagged_list(&outcome_map));
	Ok(outcome_map)
}

fn flagged_list(outcome_map: &BTreeMap<String, Outcome>) -> impl Iterator<Item = Flagged> {
	outcome_map.iter().flat_map(|(id, outcome)| {
		outcome.flag.iter().map(|(card, &flag)| Flagged {
			id: id.clone(),
			card: card.clone(),
			flag,
		})
	})
}

fn kept_list(loaded_list: &[Loaded], applied: &BTreeMap<String, ItemOutcome>) -> Vec<Loaded> {
	loaded_list
		.iter()
		.filter(|loaded| applied.get(&loaded.view.id) != Some(&ItemOutcome::Removed))
		.cloned()
		.collect()
}
