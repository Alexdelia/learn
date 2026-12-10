use store::Store;
use toml_edit::Item;

use crate::entry_map::EntryMap;
use crate::error::Error;
use crate::import_entry::Entry;
use crate::wikidata_field::AREA_YEAR_FIELD;
use crate::world_bank::is_world_bank_url;

const AMBIGUOUS_FILE: &str = "source/ambiguous.tsv";

pub(crate) fn ambiguous_list(entry_map: &EntryMap<'_>) -> Vec<(String, String)> {
	let mut list: Vec<(String, String)> = entry_map
		.values()
		.filter_map(|entry| Some((entry, &entry.row?.ambiguous)))
		.flat_map(|(entry, field_list)| {
			field_list
				.iter()
				.filter(|field| !is_settled(entry, field))
				.map(|field| (entry.id.clone(), field.clone()))
		})
		.collect();
	list.sort_unstable();
	list.dedup();
	list
}

fn is_settled(entry: &Entry<'_>, field: &str) -> bool {
	field == AREA_YEAR_FIELD
		&& entry
			.document
			.get("area")
			.and_then(Item::as_table_like)
			.and_then(|area| area.get("source"))
			.and_then(Item::as_str)
			.is_some_and(is_world_bank_url)
}

pub(crate) fn write_ambiguous(store: &Store, list: &[(String, String)]) -> Result<(), Error> {
	let line_list = list.iter().map(|pair| format!("{}\t{}\n", pair.0, pair.1));
	let text = format!("id\tfield\n{}", line_list.collect::<String>());
	store.write(AMBIGUOUS_FILE, text.as_bytes())?;
	Ok(())
}
