use anki::{Collection, FsrsFit};
use item::Store;
use jiff::Span;
use jiff::civil::Date;
use serde_json::Value;
use setting::{Base, SettingMap, load_base, load_repo, save_base, write_repo};

use crate::error::Error;
use crate::fsrs_path::fsrs_section;
use crate::gate::ensure_clean;
use crate::report::{FsrsOutcome, Report};
use crate::run::{Synced, World};
use crate::step::DECK;

const SCHEDULING_PATH: &str = "collection/scheduling";
const FSRS_FLAG: &str = "fsrs";
const WEIGHT: &str = "weight";

pub fn optimize(world: &World<'_>) -> Result<Synced, Error> {
	ensure_clean(world.runner, world.repo_root)?;
	load_repo(world.setting_store).map(drop)?;
	let base = load_base(world.setting_store)?;
	let collection = world.collection;
	collection.sync()?;
	let outcome = fit(
		collection,
		world.setting_store,
		base,
		world.clock.now().date(),
	)?;
	Ok(Synced {
		final_sync: collection.sync().map_err(Error::from),
		report: Report {
			fsrs: Some(outcome),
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
) -> Result<(), Error> {
	let base = load_base(store)?;
	if !is_fsrs_on(&base.setting) || !is_due(base.last_fit, today, every_days) {
		return Ok(());
	}
	let outcome = if has_fsrs_conflict(report) {
		FsrsOutcome::Conflict
	} else {
		fit(collection, store, base, today)?
	};
	report.fsrs = Some(outcome);
	Ok(())
}

fn fit(
	collection: &dyn Collection,
	store: &Store,
	mut base: Base,
	today: Date,
) -> Result<FsrsOutcome, Error> {
	let outcome = match collection.optimize_fsrs(DECK)? {
		FsrsFit::Changed(weight) => {
			write_weight(store, &mut base, Value::from(weight))?;
			FsrsOutcome::Optimized
		}
		FsrsFit::Declined => FsrsOutcome::TooFewReviews,
		FsrsFit::Unchanged => FsrsOutcome::Unchanged,
	};
	base.last_fit = Some(today);
	save_base(store, &base)?;
	Ok(outcome)
}

fn write_weight(store: &Store, base: &mut Base, fitted: Value) -> Result<(), Error> {
	let to_repo =
		SettingMap::from([(fsrs_section(), [(WEIGHT.to_owned(), fitted.clone())].into())]);
	write_repo(store, &to_repo, &[])?;
	base.setting
		.entry(fsrs_section())
		.or_default()
		.extend([(WEIGHT.to_owned(), fitted)]);
	Ok(())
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

fn has_fsrs_conflict(report: &Report) -> bool {
	report
		.setting_conflict
		.iter()
		.any(|entry| entry.path == fsrs_section())
}
