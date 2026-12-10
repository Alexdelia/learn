use geography::FLAG_SLOT;
use item::PictureKind;
use store::Store;
use transport::Transport;

use crate::entry_map::EntryMap;

#[derive(Default)]
pub(crate) struct FlagOutcome {
	pub failed_list: Vec<(String, String)>,
	pub missing_list: Vec<String>,
}

pub(crate) fn import_flag(
	store: &Store,
	transport: &dyn Transport,
	entry_map: &EntryMap<'_>,
) -> FlagOutcome {
	let mut outcome = FlagOutcome::default();
	for entry in entry_map.values().filter(|entry| entry.original.is_none()) {
		let Some(title) = entry.row.and_then(|row| row.flag.as_deref()) else {
			outcome.missing_list.push(entry.id.clone());
			continue;
		};
		if let Err(error) = save_flag(store, transport, &entry.id, title) {
			outcome
				.failed_list
				.push((entry.id.clone(), error.to_string()));
		}
	}
	outcome
}

fn save_flag(
	store: &Store,
	transport: &dyn Transport,
	id: &str,
	title: &str,
) -> Result<(), picture::Error> {
	let fetched = picture::compact(picture::fetch(transport, title)?)?;
	let _file = picture::save(store, id, FLAG_SLOT, PictureKind::Flag, &fetched)?;
	Ok(())
}
