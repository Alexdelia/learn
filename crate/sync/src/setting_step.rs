use anki::{Collection, SettingRead};
use setting::{
	Base, Merged, SettingMap, first_run, load_base, load_repo, merge, save_base, write_repo,
};
use store::Store;
use subject::SubjectName;

use crate::deck_list::deck_list;
use crate::error::Error;
use crate::report::{Report, SettingKey};

pub(crate) struct SettingLoad {
	base: Base,
	repo: Option<SettingMap>,
}

pub(crate) fn load_setting(store: &Store) -> Result<SettingLoad, Error> {
	let repo = load_repo(store)?;
	let base = load_base(store)?;
	Ok(SettingLoad { base, repo })
}

pub(crate) fn sync_setting(
	collection: &dyn Collection,
	store: &Store,
	loaded: &SettingLoad,
	report: &mut Report,
	name_list: &[SubjectName],
) -> Result<(), Error> {
	let deck_list = deck_list(name_list);
	let SettingRead {
		moved_back,
		setting: anki,
	} = collection.settings(&deck_list)?;
	let merged = loaded.repo.as_ref().map_or_else(
		|| first_run(&anki),
		|repo| merge(repo, &loaded.base.setting, &anki),
	);
	collection.set_settings(&deck_list, &merged.to_anki)?;
	write_repo(store, &merged.to_repo, &merged.conflict)?;
	save_base(
		store,
		&Base {
			last_fit: loaded.base.last_fit,
			setting: merged.base.clone(),
		},
	)?;
	report.moved_back = moved_back;
	if loaded.repo.is_some() {
		record(report, &merged);
	} else {
		report.setting_written = !merged.to_repo.is_empty();
	}
	Ok(())
}

fn record(report: &mut Report, merged: &Merged) {
	report.setting_pushed = key_list(&merged.to_anki);
	report.setting_pulled = key_list(&merged.to_repo);
	report.setting_conflict = merged
		.conflict
		.iter()
		.map(|entry| SettingKey {
			key: entry.key.clone(),
			path: entry.path.clone(),
		})
		.collect();
}

fn key_list(map: &SettingMap) -> Vec<SettingKey> {
	map.iter()
		.flat_map(|(path, section)| {
			section.keys().map(|key| SettingKey {
				key: key.clone(),
				path: path.clone(),
			})
		})
		.collect()
}
