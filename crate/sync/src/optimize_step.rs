use anki::{Collection, FsrsFit};
use jiff::Span;
use jiff::civil::Date;
use serde_json::Value;
use setting::{Base, SettingMap, load_base, load_repo, same_meaning, save_base, write_repo};
use store::Store;
use subject::SubjectName;

use crate::deck_list::deck_list;
use crate::error::Error;
use crate::fsrs_path::{fsrs_file, fsrs_section};
use crate::gate::ensure_clean;
use crate::report::{FsrsOutcome, Report};
use crate::run::{Synced, World};

const SCHEDULING_PATH: &str = "collection/scheduling";
const FSRS_FLAG: &str = "fsrs";
const WEIGHT: &str = "weight";

pub fn optimize(world: &World<'_>) -> Result<Synced, Error> {
	let name_list = world.name_list();
	ensure_clean(world.runner, world.repo_root, &name_list)?;
	let repo = load_repo(world.setting_store)?;
	let mut base = load_base(world.setting_store)?;
	if let Some(found) = repo {
		name_list
			.iter()
			.try_for_each(|name| ensure_weight_synced(&found, &base.setting, name))?;
	}
	let collection = world.collection;
	collection.sync()?;
	let moved_back = collection.settings(&deck_list(&name_list))?.moved_back;
	let mut fsrs = Vec::new();
	for name in &name_list {
		fsrs.push((
			*name,
			fit(collection, world.setting_store, &mut base, name)?,
		));
	}
	base.last_fit = Some(world.clock.now().date());
	save_base(world.setting_store, &base)?;
	Ok(Synced {
		final_sync: collection.sync().map_err(Error::from),
		report: Report {
			fsrs,
			moved_back,
			..Report::default()
		},
	})
}

pub(crate) fn optimize_when_due(
	collection: &dyn Collection,
	store: &Store,
	today: Date,
	every_days: u16,
	report: &mut Report,
	name_list: &[SubjectName],
) -> Result<(), Error> {
	let mut base = load_base(store)?;
	if !is_fsrs_on(&base.setting) || !is_due(base.last_fit, today, every_days) {
		return Ok(());
	}
	let mut outcome_list = Vec::new();
	for name in name_list {
		let outcome = if has_fsrs_conflict(report, name) {
			FsrsOutcome::Conflict
		} else {
			fit(collection, store, &mut base, name)?
		};
		outcome_list.push((*name, outcome));
	}
	let conflict_count = outcome_list
		.iter()
		.filter(|&&(_, outcome)| outcome == FsrsOutcome::Conflict)
		.count();
	if conflict_count == 0 {
		base.last_fit = Some(today);
	}
	if conflict_count < outcome_list.len() {
		save_base(store, &base)?;
	}
	report.fsrs.extend(outcome_list);
	Ok(())
}

fn fit(
	collection: &dyn Collection,
	store: &Store,
	base: &mut Base,
	name: &SubjectName,
) -> Result<FsrsOutcome, Error> {
	Ok(match collection.optimize_fsrs(name.deck)? {
		FsrsFit::Changed(weight) => {
			write_weight(store, base, Value::from(weight), name)?;
			FsrsOutcome::Optimized
		}
		FsrsFit::Declined => FsrsOutcome::TooFewReviews,
		FsrsFit::Unchanged => FsrsOutcome::Unchanged,
	})
}

fn write_weight(
	store: &Store,
	base: &mut Base,
	fitted: Value,
	name: &SubjectName,
) -> Result<(), Error> {
	let to_repo = SettingMap::from([(
		fsrs_section(name),
		[(WEIGHT.to_owned(), fitted.clone())].into(),
	)]);
	write_repo(store, &to_repo, &[])?;
	base.setting
		.entry(fsrs_section(name))
		.or_default()
		.extend([(WEIGHT.to_owned(), fitted)]);
	save_base(store, base)?;
	Ok(())
}

fn ensure_weight_synced(
	repo: &SettingMap,
	base: &SettingMap,
	name: &SubjectName,
) -> Result<(), Error> {
	let is_same = match (weight_of(repo, name), weight_of(base, name)) {
		(Some(repo_weight), Some(base_weight)) => same_meaning(repo_weight, base_weight),
		(None, None) => true,
		_ => false,
	};
	if is_same {
		Ok(())
	} else {
		Err(Error::UnsyncedEdit {
			file: fsrs_file(name),
			key: WEIGHT.to_owned(),
		})
	}
}

fn weight_of<'setting>(
	setting: &'setting SettingMap,
	name: &SubjectName,
) -> Option<&'setting Value> {
	setting
		.get(&fsrs_section(name))
		.and_then(|section| section.get(WEIGHT))
}

fn is_fsrs_on(setting: &SettingMap) -> bool {
	setting
		.get(SCHEDULING_PATH)
		.and_then(|section| section.get(FSRS_FLAG))
		== Some(&Value::Bool(true))
}

fn is_due(last_fit: Option<Date>, today: Date, every_days: u16) -> bool {
	last_fit.is_none_or(|fitted| today >= fitted.saturating_add(Span::new().days(every_days)))
}

fn has_fsrs_conflict(report: &Report, name: &SubjectName) -> bool {
	report
		.setting_conflict
		.iter()
		.any(|entry| entry.path == fsrs_section(name))
}
