use item::set_value;
use outline::{Feature, outline_svg};
use store::Store;
use toml_edit::{Table, Value};

use crate::entry_map::EntryMap;
use crate::error::Error;
use crate::import_entry::Entry;
use crate::natural_earth::NATURAL_EARTH_URL;
use crate::outline_id_map::outline_code_by_id;
use crate::outline_merge::merged_feature_map;

const OUTLINE_FILE: &str = "outline.svg";

pub(crate) fn import_outline(
	store: &Store,
	entry_map: &mut EntryMap<'_>,
	feature_list: &[Feature],
) -> Result<Vec<String>, Error> {
	let merged = merged_feature_map(feature_list);
	let mut missing_list = Vec::new();
	for entry in entry_map.values_mut() {
		let Some(alpha_3) = outline_alpha_3(entry) else {
			continue;
		};
		match merged.get(&alpha_3).and_then(outline_svg) {
			Some(svg) => write_outline(store, entry, &svg)?,
			None if !entry.document.contains_key("outline") => {
				missing_list.push(entry.id.clone());
			}
			None => {}
		}
	}
	Ok(missing_list)
}

fn write_outline(store: &Store, entry: &mut Entry<'_>, svg: &str) -> Result<(), Error> {
	store.write(&format!("{}/{OUTLINE_FILE}", entry.id), svg.as_bytes())?;
	write_outline_table(entry);
	Ok(())
}

fn outline_alpha_3(entry: &Entry<'_>) -> Option<String> {
	entry.row.map_or_else(
		|| outline_code_by_id(&entry.id).map(str::to_owned),
		|row| Some(entry.alpha_3().unwrap_or(&row.alpha_3).to_owned()),
	)
}

fn write_outline_table(entry: &mut Entry<'_>) {
	let mut outline = Table::new();
	set_value(&mut outline, "file", Value::from(OUTLINE_FILE));
	set_value(&mut outline, "source", Value::from(NATURAL_EARTH_URL));
	entry.replace_table("outline", outline);
}
