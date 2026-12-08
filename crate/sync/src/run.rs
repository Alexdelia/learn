extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt;
use std::path::Path;

use anki::{Collection, Model, NoteInfo};
use clock::Clock;
use process::Runner;
use store::Store;
use subject::{Subject, SubjectName};

use crate::adopt_step::adopt_unknown;
use crate::anki_web_sync::{final_sync, first_sync};
use crate::emptied_slot::emptied_slot_list;
use crate::error::Error;
use crate::gate::ensure_clean;
use crate::leech_step::leech_list;
use crate::load::{Loaded, load_all};
use crate::model::{ModelChange, ensure_model};
use crate::next_state::next_state;
use crate::note_by_id::note_by_id;
use crate::optimize_interval::optimize_every_days;
use crate::optimize_step::optimize_when_due;
use crate::order_step::order_new_card;
use crate::progress_step::{Outcome, review_all};
use crate::report::Report;
use crate::setting_step::{SettingLoad, load_setting, sync_setting};
use crate::state::{State, load_state, save_state};
use crate::step::{Context, apply};

pub struct World<'world> {
	pub clock: &'world dyn Clock,
	pub collection: &'world dyn Collection,
	pub repo_root: &'world Path,
	pub runner: &'world dyn Runner,
	pub setting_store: &'world Store,
	pub store: &'world Store,
	pub subject: &'world dyn Subject,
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
	let name = world.subject.name();
	ensure_clean(world.runner, world.repo_root, &name)?;
	let rank = rank::load(world.store)?;
	let loaded_list = load_all(world.subject, world.store)?;
	let previous = load_state(world.store)?;
	let model = world.subject.model(world.store)?;
	let setting = load_setting(world.setting_store)?;
	let every_days = optimize_every_days(world.setting_store)?;
	let collection = world.collection;
	let uploaded_early = first_sync(collection)?;
	let note_map = note_by_id(collection, &name)?;
	let appended = prepare_note_type(collection, &model, &name)?;
	let context = Context {
		collection,
		name,
		rank: rank.as_ref(),
		store: world.store,
		subject: world.subject,
	};
	let mut report = Report::default();
	settle_setting(world, &name, &setting, every_days, &mut report)?;
	let adopted = adopt_unknown(world, &note_map, &loaded_list, &previous, &mut report);
	let mut applied = BTreeMap::new();
	let finished = adopted
		.outcome
		.and_then(|()| {
			apply_all(
				&context,
				&loaded_list,
				&note_map,
				&previous,
				&mut report,
				&mut applied,
			)
		})
		.and_then(|()| {
			review_order_and_flag_emptied(world, &context, &loaded_list, &previous, &mut report)
		});
	let unreviewed = BTreeMap::new();
	let outcome_map = finished.as_ref().unwrap_or(&unreviewed);
	let mut state = next_state(&loaded_list, &applied, outcome_map, &previous);
	state.note.extend(adopted.seen);
	save_state(world.store, &state)?;
	finished.map(drop)?;
	conclude(collection, &name, report, appended, uploaded_early)
}

fn conclude(
	collection: &dyn Collection,
	name: &SubjectName,
	mut report: Report,
	appended: bool,
	uploaded_early: bool,
) -> Result<Synced, Error> {
	report.leech = leech_list(collection, name)?;
	let outcome = final_sync(collection, appended);
	report.note_type_uploaded = uploaded_early || (appended && outcome.is_ok());
	Ok(Synced {
		final_sync: outcome,
		report,
	})
}

fn prepare_note_type(
	collection: &dyn Collection,
	model: &Model,
	name: &SubjectName,
) -> Result<bool, Error> {
	let appended = ensure_model(collection, model)? == ModelChange::Appended;
	collection.create_deck(name.deck)?;
	Ok(appended)
}

fn settle_setting(
	world: &World<'_>,
	name: &SubjectName,
	setting: &SettingLoad,
	every_days: u16,
	report: &mut Report,
) -> Result<(), Error> {
	sync_setting(world.collection, world.setting_store, setting, report, name)?;
	optimize_when_due(
		world.collection,
		world.setting_store,
		world.clock.now().date(),
		every_days,
		report,
		name,
	)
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
		let id = &loaded.view.id;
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
	let note_map = note_by_id(context.collection, &context.name)?;
	let outcome_map = review_all(
		context,
		loaded_list,
		&note_map,
		previous,
		&world.clock.now(),
	)?;
	order_new_card(context.collection, context.rank, loaded_list, &outcome_map)?;
	report.emptied = emptied_slot_list(&note_map, &outcome_map, context.subject.card_list());
	Ok(outcome_map)
}
