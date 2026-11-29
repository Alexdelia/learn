extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt;
use std::path::Path;

use anki::{Collection, NoteInfo};
use clock::Clock;
use item::Store;
use process::Runner;

use crate::error::Error;
use crate::gate::ensure_clean;
use crate::load::{Loaded, load_all};
use crate::model::{ensure_model, load_model};
use crate::next_state::next_state;
use crate::order_step::order_new_card;
use crate::progress_step::review_all;
use crate::rank_label::load_rank;
use crate::report::Report;
use crate::state::{load_state, save_state};
use crate::step::{Context, DECK, apply};

const NOTE_QUERY: &str = "note:learn-chemistry";

pub struct World<'world> {
	pub clock: &'world dyn Clock,
	pub collection: &'world dyn Collection,
	pub repo_root: &'world Path,
	pub runner: &'world dyn Runner,
	pub store: &'world Store,
}

impl fmt::Debug for World<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("World").finish_non_exhaustive()
	}
}

pub fn run(world: &World<'_>) -> Result<Report, Error> {
	ensure_clean(world.runner, world.repo_root)?;
	let loaded_list = load_all(world.store)?;
	let rank = load_rank(world.store)?;
	let previous = load_state(world.store)?;
	let model = load_model(world.store)?;
	let collection = world.collection;
	collection.sync()?;
	let note_map = note_by_id(collection)?;
	ensure_model(collection, &model)?;
	collection.create_deck(DECK)?;
	let context = Context {
		collection,
		rank: rank.as_ref(),
		store: world.store,
	};
	let mut report = Report::default();
	let mut applied_list = Vec::new();
	for loaded in &loaded_list {
		let id = &loaded.item.id;
		let applied = apply(
			&context,
			loaded,
			note_map.get(id),
			previous.note.get(id),
			&mut report,
		)?;
		applied_list.push((id.clone(), applied));
	}
	report.unknown = unknown_list(&note_map, &loaded_list);
	let outcome_map = review_all(
		&context,
		&loaded_list,
		&note_by_id(collection)?,
		&previous,
		&world.clock.now(),
	)?;
	order_new_card(collection, rank.as_ref(), &loaded_list, &outcome_map)?;
	save_state(
		world.store,
		&next_state(collection, applied_list, &outcome_map)?,
	)?;
	collection.sync()?;
	Ok(report)
}

fn note_by_id(collection: &dyn Collection) -> Result<BTreeMap<String, NoteInfo>, Error> {
	let note_list = collection.notes_info(&collection.find_notes(NOTE_QUERY)?)?;
	let key_list: Vec<String> = note_list.iter().map(note_key).collect();
	for key in &key_list {
		let count = key_list.iter().filter(|other| *other == key).count();
		if count > 1 {
			return Err(Error::DuplicateNote {
				count,
				id: key.clone(),
			});
		}
	}
	Ok(key_list.into_iter().zip(note_list).collect())
}

fn note_key(note: &NoteInfo) -> String {
	note.field
		.get("id")
		.filter(|id| !id.is_empty())
		.cloned()
		.unwrap_or_else(|| format!("note {}", note.note_id))
}

fn unknown_list(note_map: &BTreeMap<String, NoteInfo>, loaded_list: &[Loaded]) -> Vec<String> {
	note_map
		.keys()
		.filter(|id| !loaded_list.iter().any(|loaded| loaded.item.id == **id))
		.cloned()
		.collect()
}
