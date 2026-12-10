extern crate alloc;

use alloc::collections::BTreeMap;

use item::set_value;
use outline::{Feature, outline_svg};
use store::Store;
use toml_edit::{Table, Value};

use crate::entry_map::EntryMap;
use crate::error::Error;
use crate::import_entry::Entry;
use crate::natural_earth::NATURAL_EARTH_URL;
use crate::outline_merge::merged_feature_map;

const OUTLINE_FILE: &str = "outline.svg";

pub(crate) fn import_outline(
	store: &Store,
	entry_map: &mut EntryMap<'_>,
	feature_list: &[Feature],
) -> Result<Vec<String>, Error> {
	let merged = merged_feature_map(feature_list);
	let mut missing_list = Vec::new();
	for entry in entry_map.values_mut().filter(|entry| entry.row.is_some()) {
		match drawn_svg(entry, &merged) {
			Some(svg) => write_outline(store, entry, &svg)?,
			None if !entry.document.contains_key("outline") => {
				missing_list.push(entry.id.clone());
			}
			None => {}
		}
	}
	Ok(missing_list)
}

fn drawn_svg(entry: &Entry<'_>, merged: &BTreeMap<String, Feature>) -> Option<String> {
	entry_alpha_3(entry)
		.and_then(|alpha_3| merged.get(&alpha_3))
		.and_then(outline_svg)
}

fn write_outline(store: &Store, entry: &mut Entry<'_>, svg: &str) -> Result<(), Error> {
	store.write(&format!("{}/{OUTLINE_FILE}", entry.id), svg.as_bytes())?;
	write_outline_table(entry);
	Ok(())
}

fn entry_alpha_3(entry: &Entry<'_>) -> Option<String> {
	entry
		.alpha_3()
		.or_else(|| entry.row.map(|row| row.alpha_3.as_str()))
		.map(str::to_owned)
}

fn write_outline_table(entry: &mut Entry<'_>) {
	let mut outline = Table::new();
	set_value(&mut outline, "file", Value::from(OUTLINE_FILE));
	set_value(&mut outline, "source", Value::from(NATURAL_EARTH_URL));
	entry.replace_table("outline", outline);
}
