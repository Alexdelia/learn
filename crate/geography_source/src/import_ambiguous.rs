use store::Store;

use crate::entry_map::EntryMap;
use crate::error::Error;

const AMBIGUOUS_FILE: &str = "source/ambiguous.tsv";

pub(crate) fn ambiguous_list(entry_map: &EntryMap<'_>) -> Vec<(String, String)> {
	let mut list: Vec<(String, String)> = entry_map
		.values()
		.filter_map(|entry| Some((entry.id.as_str(), &entry.row?.ambiguous)))
		.flat_map(|(id, field_list)| {
			field_list
				.iter()
				.map(move |field| (id.to_owned(), field.clone()))
		})
		.collect();
	list.sort_unstable();
	list.dedup();
	list
}

pub(crate) fn write_ambiguous(store: &Store, list: &[(String, String)]) -> Result<(), Error> {
	let line_list = list.iter().map(|pair| format!("{}\t{}\n", pair.0, pair.1));
	let text = format!("id\tfield\n{}", line_list.collect::<String>());
	store.write(AMBIGUOUS_FILE, text.as_bytes())?;
	Ok(())
}
