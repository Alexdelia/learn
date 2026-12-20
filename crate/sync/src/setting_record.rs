use setting::{Merged, SettingMap};

use crate::report::{Report, SettingKey};

pub(crate) fn record_merged(report: &mut Report, merged: &Merged) {
	report.setting_pushed.extend(key_list(&merged.to_anki));
	report.setting_pulled.extend(key_list(&merged.to_repo));
	report
		.setting_conflict
		.extend(merged.conflict.iter().map(|entry| SettingKey {
			key: entry.key.clone(),
			path: entry.path.clone(),
		}));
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
