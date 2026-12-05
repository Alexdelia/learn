extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt;
use std::path::Path;

use anki::{Collection, NoteInfo};
use clock::Clock;
use item::Store;
use process::Runner;

use crate::adopt_step::adopt_all;
use crate::emptied_slot::emptied_slot_list;
use crate::error::Error;
use crate::gate::ensure_clean;
use crate::leech_step::leech_list;
use crate::load::{Loaded, load_all};
use crate::model::{ModelChange, ensure_model, load_model};
use crate::next_state::next_state;
use crate::note_by_id::note_by_id;
use crate::optimize_interval::optimize_every_days;
use crate::optimize_step::optimize_when_due;
use crate::order_step::order_new_card;
use crate::progress_step::{Outcome, review_all};
use crate::report::Report;
use crate::setting_step::{SettingLoad, load_setting, sync_setting};
use crate::state::{Seen, State, load_state, save_state};
use crate::step::{Context, DECK, apply};

pub struct World<'world> {
	pub clock: &'world dyn Clock,
	pub collection: &'world dyn Collection,
	pub repo_root: &'world Path,
	pub runner: &'world dyn Runner,
	pub setting_store: &'world Store,
	pub store: &'world Store,
}

impl fmt::Debug for World<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("World").finish_non_exhaustive()
	}
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Synced {
	pub final_sync: Result<(), Error>,
	pub report: Report,
}

pub fn run(world: &World<'_>) -> Result<Synced, Error> {
	ensure_clean(world.runner, world.repo_root)?;
	let loaded_list = load_all(world.store)?;
	let rank = rank::load(world.store)?;
	let previous = load_state(world.store)?;
	let model = load_model(world.store)?;
	let setting = load_setting(world.setting_store)?;
	let every_days = optimize_every_days(world.setting_store)?;
	let collection = world.collection;
	let uploaded_early = first_sync(collection)?;
	let note_map = note_by_id(collection)?;
	let appended = ensure_model(collection, &model)? == ModelChange::Appended;
	collection.create_deck(DECK)?;
	let context = Context {
		collection,
		rank: rank.as_ref(),
		store: world.store,
	};
	let mut report = Report::default();
	let adopted = adopt_unknown(world, &note_map, &loaded_list, &previous, &mut report)?;
	settle_setting(world, &setting, every_days, &mut report)?;
	let mut applied = BTreeMap::new();
	let finished = apply_all(
		&context,
		&loaded_list,
		&note_map,
		&previous,
		&mut report,
		&mut applied,
	)
	.and_then(|()| {
		review_order_and_flag_emptied(world, &context, &loaded_list, &previous, &mut report)
	});
	let unreviewed = BTreeMap::new();
	let outcome_map = finished.as_ref().unwrap_or(&unreviewed);
	let mut state = next_state(&loaded_list, &applied, outcome_map, &previous);
	state.note.extend(adopted);
	save_state(world.store, &state)?;
	finished.map(drop)?;
	report.leech = leech_list(collection)?;
	let outcome = final_sync(collection, appended);
	report.note_type_uploaded = uploaded_early || (appended && outcome.is_ok());
	Ok(Synced {
		final_sync: outcome,
		report,
	})
}

fn settle_setting(
	world: &World<'_>,
	setting: &SettingLoad,
	every_days: u16,
	report: &mut Report,
) -> Result<(), Error> {
	sync_setting(world.collection, world.setting_store, setting, report)?;
	optimize_when_due(
		world.collection,
		world.setting_store,
		world.clock.now().date(),
		every_days,
		report,
	)
}

fn first_sync(collection: &dyn Collection) -> Result<bool, Error> {
	let error = match collection.sync() {
		Ok(()) => return Ok(false),
		Err(error) => error,
	};
	if matches!(error, anki::Error::FullSyncNeeded(_)) && collection.has_unsynced_schema_change()? {
		collection.sync_with_upload()?;
		return Ok(true);
	}
	Err(error.into())
}

fn final_sync(collection: &dyn Collection, appended: bool) -> Result<(), Error> {
	if appended {
		collection.sync_with_upload()
	} else {
		collection.sync()
	}
	.map_err(Error::from)
}

fn apply_all(
	context: &Context<'_>,
	loaded_list: &[Loaded],
	note_map: &BTreeMap<String, NoteInfo>,
	previous: &State,
	report: &mut Report,
	applied: &mut BTreeMap<String, i64>,
) -> Result<(), Error> {
	for loaded in loaded_list {
		let id = &loaded.item.id;
		let recorded = apply(
			context,
			loaded,
			note_map.get(id),
			previous.note.get(id),
			report,
		)?;
		applied.extend([(id.clone(), recorded)]);
	}
	Ok(())
}

fn review_order_and_flag_emptied(
	world: &World<'_>,
	context: &Context<'_>,
	loaded_list: &[Loaded],
	previous: &State,
	report: &mut Report,
) -> Result<BTreeMap<String, Outcome>, Error> {
	let note_map = note_by_id(context.collection)?;
	let outcome_map = review_all(
		context,
		loaded_list,
		&note_map,
		previous,
		&world.clock.now(),
	)?;
	order_new_card(context.collection, context.rank, loaded_list, &outcome_map)?;
	report.emptied = emptied_slot_list(&note_map, &outcome_map);
	Ok(outcome_map)
}

fn adopt_unknown(
	world: &World<'_>,
	note_map: &BTreeMap<String, NoteInfo>,
	loaded_list: &[Loaded],
	previous: &State,
	report: &mut Report,
) -> Result<BTreeMap<String, Seen>, Error> {
	adopt_all(
		world.collection,
		world.store,
		&unknown_note_list(note_map, loaded_list),
		previous,
		report,
	)
}

fn unknown_note_list<'note>(
	note_map: &'note BTreeMap<String, NoteInfo>,
	loaded_list: &[Loaded],
) -> Vec<&'note NoteInfo> {
	note_map
		.iter()
		.filter(|&(id, _)| !loaded_list.iter().any(|loaded| loaded.item.id == *id))
		.map(|(_, note)| note)
		.collect()
}
