use store::Store;

use crate::entry_map::EntryMap;
use crate::error::Error;

#[derive(Default)]
pub(crate) struct Written {
	pub created_list: Vec<String>,
	pub refreshed_list: Vec<String>,
}

pub(crate) fn write_entry_map(store: &Store, entry_map: &EntryMap<'_>) -> Result<Written, Error> {
	let mut written = Written::default();
	for entry in entry_map.values() {
		let text = entry.document.to_string();
		match entry.original.as_deref() {
			None => written.created_list.push(entry.id.clone()),
			Some(original) if original != text => written.refreshed_list.push(entry.id.clone()),
			Some(_) => continue,
		}
		store.write_item_text(&entry.id, &text)?;
	}
	Ok(written)
}
