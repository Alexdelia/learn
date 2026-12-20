use crate::merge::{Merged, merge};
use crate::section::{Section, SettingMap};

#[must_use]
pub fn repo_first(repo: &SettingMap, anki: &SettingMap) -> Merged {
	merge(repo, &anki_on_repo_key(repo, anki), anki)
}

fn anki_on_repo_key(repo: &SettingMap, anki: &SettingMap) -> SettingMap {
	let mut shared_map = SettingMap::new();
	for (path, section) in anki {
		let shared = shared_section(repo.get(path), section);
		if !shared.is_empty() {
			let _previous = shared_map.insert(path.clone(), shared);
		}
	}
	shared_map
}

fn shared_section(repo_section: Option<&Section>, anki_section: &Section) -> Section {
	let mut shared = Section::new();
	for (key, value) in anki_section {
		let in_repo = repo_section
			.and_then(|section| section.get(key))
			.is_some_and(|repo_value| !repo_value.is_null());
		if in_repo && !value.is_null() {
			let _previous = shared.insert(key.clone(), value.clone());
		}
	}
	shared
}
