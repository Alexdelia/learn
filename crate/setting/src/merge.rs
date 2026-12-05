extern crate alloc;

use alloc::collections::BTreeSet;

use serde_json::Value;

use crate::same_meaning::same_meaning;
use crate::section::{Conflict, Section, SettingMap};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Merged {
	pub base: SettingMap,
	pub conflict: Vec<Conflict>,
	pub to_anki: SettingMap,
	pub to_repo: SettingMap,
}

enum Decision {
	Agree(Value),
	Conflict(Value, Value),
	Keep,
	ToAnki(Value),
	ToRepo(Value),
}

#[must_use]
pub fn first_run(anki: &SettingMap) -> Merged {
	let setting: SettingMap = anki
		.iter()
		.filter_map(|(path, section)| {
			let known = non_null(section);
			(!known.is_empty()).then(|| (path.clone(), known))
		})
		.collect();
	Merged {
		base: setting.clone(),
		to_repo: setting,
		..Merged::default()
	}
}

fn non_null(section: &Section) -> Section {
	let mut known = section.clone();
	known.retain(|_key, value| !value.is_null());
	known
}

#[must_use]
pub fn merge(repo: &SettingMap, base: &SettingMap, anki: &SettingMap) -> Merged {
	let mut merged = Merged {
		base: base.clone(),
		..Merged::default()
	};
	for (path, key) in key_set(&[repo, base, anki]) {
		let decision = decide(
			lookup(repo, &path, &key),
			lookup(base, &path, &key),
			lookup(anki, &path, &key),
		);
		record(&mut merged, path, key, decision);
	}
	merged
}

fn key_set(map_list: &[&SettingMap]) -> BTreeSet<(String, String)> {
	map_list
		.iter()
		.flat_map(|map| {
			map.iter()
				.flat_map(|(path, section)| section.keys().map(|key| (path.clone(), key.clone())))
		})
		.collect()
}

fn lookup<'map>(map: &'map SettingMap, path: &str, key: &str) -> &'map Value {
	map.get(path)
		.and_then(|section| section.get(key))
		.unwrap_or(&Value::Null)
}

fn decide(repo: &Value, base: &Value, anki: &Value) -> Decision {
	match (!same_meaning(repo, base), !same_meaning(anki, base)) {
		(false, false) => Decision::Keep,
		(true, false) => Decision::ToAnki(repo.clone()),
		(false, true) => Decision::ToRepo(anki.clone()),
		(true, true) if same_meaning(repo, anki) => Decision::Agree(repo.clone()),
		(true, true) => Decision::Conflict(repo.clone(), anki.clone()),
	}
}

fn record(merged: &mut Merged, path: String, key: String, decision: Decision) {
	match decision {
		Decision::Keep => {}
		Decision::ToAnki(value) => {
			set_base(&mut merged.base, &path, &key, &value);
			put(&mut merged.to_anki, path, key, value);
		}
		Decision::ToRepo(value) => {
			set_base(&mut merged.base, &path, &key, &value);
			put(&mut merged.to_repo, path, key, value);
		}
		Decision::Agree(value) => set_base(&mut merged.base, &path, &key, &value),
		Decision::Conflict(repo, anki) => {
			set_base(&mut merged.base, &path, &key, &anki);
			merged.conflict.push(Conflict {
				anki,
				key,
				path,
				repo,
			});
		}
	}
}

fn put(map: &mut SettingMap, path: String, key: String, value: Value) {
	let _previous = map.entry(path).or_default().insert(key, value);
}

fn set_base(base: &mut SettingMap, path: &str, key: &str, value: &Value) {
	if value.is_null() {
		let section_is_empty = base.get_mut(path).is_some_and(|section| {
			let _removed = section.remove(key);
			section.is_empty()
		});
		if section_is_empty {
			let _removed = base.remove(path);
		}
	} else {
		put(base, path.to_owned(), key.to_owned(), value.clone());
	}
}
