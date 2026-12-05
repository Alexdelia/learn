use anki::{FsrsFit, SettingMap};
use serde_json::Value;

use crate::state::State;
use crate::state::deck_folder::deck_folder;

const WEIGHT: &str = "weight";

pub(crate) fn optimize(state: &mut State, deck: &str) -> FsrsFit {
	state.optimize_count = state.optimize_count.saturating_add(1);
	let Some(fit) = state.fsrs_fit.clone() else {
		return FsrsFit::Declined;
	};
	let path = format!("deck/{}/fsrs", deck_folder(deck));
	let fitted = Value::from(fit.clone());
	if current_weight(&state.setting_map, &path) == Some(&fitted) {
		return FsrsFit::Unchanged;
	}
	state
		.setting_map
		.entry(path)
		.or_default()
		.extend([(WEIGHT.to_owned(), fitted)]);
	FsrsFit::Changed(fit)
}

fn current_weight<'map>(setting_map: &'map SettingMap, path: &str) -> Option<&'map Value> {
	let section = setting_map.get(path)?;
	section.get(WEIGHT)
}
