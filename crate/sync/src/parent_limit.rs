use serde_json::Value;
use setting::{Section, SettingMap};
use subject::SubjectName;

use crate::error::Error;

const PARENT_DECK: &str = "learn";
const LIMIT_LIST: [&str; 2] = ["new_per_day", "review_per_day"];

pub(crate) fn ensure_parent_limits(
	setting: &SettingMap,
	name_list: &[SubjectName],
) -> Result<(), Error> {
	for kind in LIMIT_LIST {
		let (key, parent_value) = effective_limit(setting, PARENT_DECK, kind);
		let subject_list: Vec<(String, i64)> = name_list
			.iter()
			.map(|name| {
				(
					name.deck.to_owned(),
					effective_limit(setting, &name.deck_folder(), kind).1,
				)
			})
			.collect();
		let minimum: i64 = subject_list.iter().map(|&(_, value)| value).sum();
		if parent_value < minimum {
			return Err(Error::ParentLimit {
				key,
				value: parent_value,
				subject_list,
				minimum,
			});
		}
	}
	Ok(())
}

fn effective_limit(setting: &SettingMap, folder: &str, kind: &str) -> (String, i64) {
	let path = format!("deck/{folder}/daily_limit");
	let section = setting.get(&path);
	let override_key = format!("this_deck_{kind}");
	if let Some(value) = raw_limit(section, &override_key) {
		return (override_key, integer_value(value));
	}
	(
		kind.to_owned(),
		raw_limit(section, kind).map_or(0, integer_value),
	)
}

fn raw_limit<'setting>(
	daily_limit: Option<&'setting Section>,
	key: &str,
) -> Option<&'setting Value> {
	daily_limit
		.and_then(|found_section| found_section.get(key))
		.filter(|value| !value.is_null())
}

fn integer_value(value: &Value) -> i64 {
	value.as_i64().unwrap_or(0)
}
