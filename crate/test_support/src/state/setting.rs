use anki::{Error, SettingMap};

use crate::state::State;

const DECK_PREFIX: &str = "learn::";

pub(crate) fn merge(
	state: &mut State,
	deck_list: &[&str],
	change: &SettingMap,
) -> Result<(), Error> {
	let folder_list = folder_list_of(deck_list);
	if let Some(path) = change.keys().find(|path| !is_listed(path, &folder_list)) {
		return Err(Error::Anki(format!(
			"setting path is not in deckList: {path}"
		)));
	}
	for (path, key_value) in change {
		let section = state.setting_map.entry(path.clone()).or_default();
		for (key, value) in key_value {
			if value.is_null() {
				section.retain(|existing, _| existing != key);
			} else {
				section.extend([(key.clone(), value.clone())]);
			}
		}
	}
	Ok(())
}

pub(crate) fn of_decks(state: &State, deck_list: &[&str]) -> SettingMap {
	let folder_list = folder_list_of(deck_list);
	state
		.setting_map
		.iter()
		.filter(|&(path, _)| is_listed(path, &folder_list))
		.map(|(path, key_value)| (path.clone(), key_value.clone()))
		.collect()
}

fn folder_list_of(deck_list: &[&str]) -> Vec<String> {
	deck_list
		.iter()
		.map(|deck| {
			deck.strip_prefix(DECK_PREFIX)
				.unwrap_or(deck)
				.replace("::", "/")
		})
		.collect()
}

fn is_listed(path: &str, folder_list: &[String]) -> bool {
	path.starts_with("collection/")
		|| folder_list.iter().any(|folder| {
			path.strip_prefix("deck/")
				.and_then(|rest| rest.strip_prefix(folder.as_str()))
				.and_then(|rest| rest.strip_prefix('/'))
				.is_some_and(|section| !section.contains('/'))
		})
}
