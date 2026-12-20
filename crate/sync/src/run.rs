extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt;
use std::path::Path;

use anki::{Collection, DesktopFile, NoteInfo};
use clock::Clock;
use process::Runner;
use store::Store;
use subject::{Subject, SubjectName};

use crate::anki_web_sync::{final_sync, first_sync};
use crate::desktop_step::sync_desktop;
use crate::edited_note_id_guard::ensure_no_edited_note_id;
use crate::error::Error;
use crate::every_note_guard::ensure_some_note_left;
use crate::gate::ensure_clean;
use crate::leech_step::leech_list;
use crate::model::{ModelChange, ensure_model};
use crate::note_by_id::note_by_id;
use crate::optimize_interval::optimize_every_days;
use crate::optimize_step::optimize_when_due;
use crate::repo_media::push_repo_media;
use crate::report::Report;
use crate::setting_step::{SettingLoad, load_setting, sync_setting};
use crate::subject_scope::{Scope, load_scope};
use crate::subject_sync::sync_subject;

pub struct World<'world> {
	pub clock: &'world dyn Clock,
	pub collection: &'world dyn Collection,
	pub desktop: &'world dyn DesktopFile,
	pub repo_root: &'world Path,
	pub runner: &'world dyn Runner,
	pub setting_store: &'world Store,
	pub subject_list: &'world [&'world dyn Subject],
}

impl World<'_> {
	pub(crate) fn name_list(&self) -> Vec<SubjectName> {
		self.subject_list
			.iter()
			.map(|subject| subject.name())
			.collect()
	}
}

impl fmt::Debug for World<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("World").finish_non_exhaustive()
	}
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Synced {
	pub outcome: Result<(), Error>,
	pub report: Report,
}

pub fn run(world: &World<'_>) -> Result<Synced, Error> {
	let name_list = world.name_list();
	ensure_clean(world.runner, world.repo_root, &name_list)?;
	let store_list: Vec<Store> = name_list
		.iter()
		.map(|name| Store::new(world.repo_root.join(name.dir)))
		.collect();
	let scope_list = world
		.subject_list
		.iter()
		.zip(&store_list)
		.map(|(subject, store)| load_scope(world.collection, *subject, store))
		.collect::<Result<Vec<_>, _>>()?;
	let setting = load_setting(world.setting_store)?;
	let every_days = optimize_every_days(world.setting_store)?;
	let collection = world.collection;
	let uploaded_early = first_sync(collection)?;
	let note_map_list = read_note_map_list(collection, &scope_list)?;
	ensure_no_edited_note_id(&scope_list, &note_map_list)?;
	ensure_some_note_left(&scope_list, &note_map_list)?;
	let appended = prepare_note_type(collection, &scope_list)?;
	push_repo_media(collection, &Store::new(world.repo_root.to_path_buf()))?;
	let mut report = Report::default();
	settle_setting(world, &name_list, &setting, every_days, &mut report)?;
	match sync_every_subject(world.clock, &scope_list, &note_map_list, &mut report) {
		Ok(()) => conclude(collection, &name_list, report, appended, uploaded_early),
		Err(error) => {
			report.note_type_uploaded = uploaded_early;
			Ok(Synced {
				outcome: Err(error),
				report,
			})
		}
	}
}

fn sync_every_subject(
	clock: &dyn Clock,
	scope_list: &[Scope<'_>],
	note_map_list: &[BTreeMap<String, NoteInfo>],
	report: &mut Report,
) -> Result<(), Error> {
	for (scope, note_map) in scope_list.iter().zip(note_map_list) {
		sync_subject(clock, scope, note_map, report)?;
	}
	Ok(())
}

fn conclude(
	collection: &dyn Collection,
	name_list: &[SubjectName],
	mut report: Report,
	appended: bool,
	uploaded_early: bool,
) -> Result<Synced, Error> {
	report.leech = leech_list(collection, name_list)?;
	let outcome = final_sync(collection, appended);
	report.note_type_uploaded = uploaded_early || (appended && outcome.is_ok());
	Ok(Synced { outcome, report })
}

fn read_note_map_list(
	collection: &dyn Collection,
	scope_list: &[Scope<'_>],
) -> Result<Vec<BTreeMap<String, NoteInfo>>, Error> {
	scope_list
		.iter()
		.map(|scope| note_by_id(collection, &scope.context.name))
		.collect()
}

fn prepare_note_type(collection: &dyn Collection, scope_list: &[Scope<'_>]) -> Result<bool, Error> {
	let mut appended = false;
	for scope in scope_list {
		let change = ensure_model(collection, &scope.model)?;
		appended |= change == ModelChange::Appended;
		collection.create_deck(scope.context.name.deck)?;
	}
	Ok(appended)
}

fn settle_setting(
	world: &World<'_>,
	name_list: &[SubjectName],
	setting: &SettingLoad,
	every_days: u16,
	report: &mut Report,
) -> Result<(), Error> {
	sync_setting(
		world.collection,
		world.setting_store,
		setting,
		report,
		name_list,
	)?;
	sync_desktop(
		world.desktop,
		world.setting_store,
		setting.desktop(),
		report,
	)?;
	optimize_when_due(
		world.collection,
		world.setting_store,
		world.clock.now().date(),
		every_days,
		report,
		name_list,
	)
}
