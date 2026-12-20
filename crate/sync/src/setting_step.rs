use anki::{Collection, SettingRead};
use setting::{
	Base, Merged, SettingMap, first_run, load_base, load_repo, merge, save_base, write_repo,
};
use store::Store;
use subject::SubjectName;

use crate::deck_list::deck_list;
use crate::error::Error;
use crate::parent_limit::ensure_parent_limits;
use crate::report::{Report, SettingKey, SkippedSetting};
use crate::skipped_key::{keep_skipped_base, take_skipped, without_skipped};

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
	let (merged, skipped) = merge_writable(loaded, anki);
	report.setting_skipped = skipped;
	if let Err(error) = ensure_parent_limits(&merged.base, name_list) {
		write_repo(store, &merged.to_repo, &merged.conflict)?;
		save_base(
			store,
			&Base {
				last_fit: loaded.base.last_fit,
				setting: base_before_push(&merged.base, &loaded.base.setting, &merged.to_anki),
			},
		)?;
		return Err(error);
	}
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

fn merge_writable(loaded: &SettingLoad, mut anki: SettingMap) -> (Merged, Vec<SkippedSetting>) {
	let skipped = take_skipped(&mut anki);
	let previous = &loaded.base.setting;
	let mut merged = loaded.repo.as_ref().map_or_else(
		|| first_run(&anki),
		|repo| {
			merge(
				&without_skipped(repo, &skipped),
				&without_skipped(previous, &skipped),
				&anki,
			)
		},
	);
	keep_skipped_base(&mut merged.base, previous, &skipped);
	(merged, skipped)
}

fn base_before_push(
	merged_base: &SettingMap,
	previous_base: &SettingMap,
	to_anki: &SettingMap,
) -> SettingMap {
	let mut base = merged_base.clone();
	for (path, change_section) in to_anki {
		for key in change_section.keys() {
			let previous = previous_base
				.get(path)
				.and_then(|base_section| base_section.get(key))
				.filter(|value| !value.is_null());
			if let Some(value) = previous {
				drop(
					base.entry(path.clone())
						.or_default()
						.insert(key.clone(), value.clone()),
				);
			} else {
				remove_base_key(&mut base, path, key);
			}
		}
	}
	base
}

fn remove_base_key(base: &mut SettingMap, path: &str, key: &str) {
	let section_is_empty = base.get_mut(path).is_some_and(|section| {
		let _removed = section.remove(key);
		section.is_empty()
	});
	if section_is_empty {
		let _removed = base.remove(path);
	}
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
