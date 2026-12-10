extern crate alloc;

use alloc::collections::BTreeMap;

use store::Store;

use crate::entry_match::{ExistingEntry, entry_match};
use crate::error::Error;
use crate::import_entry::Entry;
use crate::wikidata_row::WikidataRow;

pub(crate) type EntryMap<'row> = BTreeMap<String, Entry<'row>>;

pub(crate) fn load_entry_map<'row>(store: &Store) -> Result<EntryMap<'row>, Error> {
	store
		.item_id_list()?
		.into_iter()
		.map(|id| {
			let entry = Entry::existing(id.clone(), store.item_text(&id)?)?;
			Ok((id, entry))
		})
		.collect()
}

pub(crate) fn attach_row_list<'row>(
	entry_map: &mut EntryMap<'row>,
	row_list: &'row [WikidataRow],
) -> Result<(), Error> {
	let existing_list: Vec<ExistingEntry> = entry_map
		.values()
		.map(|entry| ExistingEntry {
			alpha_2: entry.alpha_2().map(str::to_owned),
			id: entry.id.clone(),
		})
		.collect();
	for (id, row) in entry_match(&existing_list, row_list)?
		.into_iter()
		.zip(row_list)
	{
		entry_map
			.entry(id.clone())
			.or_insert_with(|| Entry::seeded(id, row))
			.row = Some(row);
	}
	Ok(())
}
