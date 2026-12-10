use item::set_value;
use toml_edit::{Item, Value};

use crate::error::Error;
use crate::import_entry::Entry;
use crate::wikidata_entity::is_wikidata_entity_url;
use crate::world_bank::is_world_bank_url;

pub(crate) struct DatedFigure {
	pub source: String,
	pub value: Value,
	pub year: u16,
}

pub(crate) fn write_figure(
	entry: &mut Entry<'_>,
	name: &str,
	figure: Option<DatedFigure>,
) -> Result<(), Error> {
	let Some(found) = figure.filter(|_| !has_other_source(entry, name)) else {
		return Ok(());
	};
	let table = entry.table_mut(name)?;
	set_value(table, "value", found.value);
	set_value(table, "year", Value::from(i64::from(found.year)));
	set_value(table, "source", Value::from(found.source));
	Ok(())
}

fn has_other_source(entry: &Entry<'_>, name: &str) -> bool {
	entry
		.document
		.get(name)
		.and_then(Item::as_table_like)
		.and_then(|table| table.get("source"))
		.and_then(Item::as_str)
		.is_some_and(|source| !is_world_bank_url(source) && !is_wikidata_entity_url(source))
}
