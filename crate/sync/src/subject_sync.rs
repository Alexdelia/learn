extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use clock::Clock;

use crate::adopt_step::adopt_unknown;
use crate::emptied_slot::emptied_slot_list;
use crate::error::Error;
use crate::held::is_held;
use crate::next_state::next_state;
use crate::note_by_id::note_by_id;
use crate::order_step::order_new_card;
use crate::progress_step::{Outcome, review_all};
use crate::report::Report;
use crate::state::{State, save_state};
use crate::step::apply;
use crate::subject_scope::Scope;

pub(crate) fn sync_subject(
	clock: &dyn Clock,
	scope: &Scope<'_>,
	note_map: &BTreeMap<String, NoteInfo>,
	report: &mut Report,
) -> Result<(), Error> {
	let adopted = adopt_unknown(
		&scope.context,
		note_map,
		&scope.loaded_list,
		&scope.previous,
		report,
	);
	let mut applied = BTreeMap::new();
	let finished = adopted
		.outcome
		.and_then(|()| apply_all(scope, note_map, report, &mut applied))
		.and_then(|()| review_order_and_flag_emptied(clock, scope, report));
	let unreviewed = BTreeMap::new();
	let outcome_map = finished.as_ref().unwrap_or(&unreviewed);
	let mut state = next_state(&scope.loaded_list, &applied, outcome_map, &scope.previous);
	state.note.extend(adopted.seen);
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
	applied: &mut BTreeMap<String, i64>,
) -> Result<(), Error> {
	for loaded in &scope.loaded_list {
		let id = &loaded.view.id;
		if is_held(loaded, note_map) {
			report.held.push(id.clone());
			continue;
		}
		let recorded = apply(
			&scope.context,
			loaded,
			note_map.get(id),
			scope.previous.note.get(id),
			report,
		)?;
		applied.extend([(id.clone(), recorded)]);
	}
	Ok(())
}

fn review_order_and_flag_emptied(
	clock: &dyn Clock,
	scope: &Scope<'_>,
	report: &mut Report,
) -> Result<BTreeMap<String, Outcome>, Error> {
	let context = &scope.context;
	let note_map = note_by_id(context.collection, &context.name)?;
	let outcome_map = review_all(
		context,
		&scope.loaded_list,
		&note_map,
		&scope.previous,
		&clock.now(),
	)?;
	order_new_card(
		context.collection,
		context.subject,
		context.store,
		&scope.loaded_list,
		&outcome_map,
	)?;
	report.emptied.extend(emptied_slot_list(
		&note_map,
		&outcome_map,
		context.subject.card_list(),
	));
	Ok(outcome_map)
}
