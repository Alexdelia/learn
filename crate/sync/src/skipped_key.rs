use setting::{SettingMap, unwritable};

use crate::report::SkippedSetting;

pub(crate) fn take_skipped(anki: &mut SettingMap) -> Vec<SkippedSetting> {
	let mut skipped = Vec::new();
	for (path, section) in anki.iter_mut() {
		section.retain(|key, value| {
			let reason = unwritable(key, value);
			if let Some(found) = reason {
				skipped.push(SkippedSetting {
					key: key.clone(),
					path: path.clone(),
					reason: found,
				});
			}
			reason.is_none()
		});
	}
	skipped
}

pub(crate) fn without_skipped(map: &SettingMap, skipped: &[SkippedSetting]) -> SettingMap {
	let mut kept = map.clone();
	for entry in skipped {
		if let Some(section) = kept.get_mut(&entry.path) {
			let _removed = section.remove(&entry.key);
		}
	}
	kept
}

pub(crate) fn keep_skipped_base(
	base: &mut SettingMap,
	previous: &SettingMap,
	skipped: &[SkippedSetting],
) {
	for entry in skipped {
		let previous_value = previous
			.get(&entry.path)
			.and_then(|section| section.get(&entry.key));
		if let Some(value) = previous_value {
			let _replaced = base
				.entry(entry.path.clone())
				.or_default()
				.insert(entry.key.clone(), value.clone());
		}
	}
}
