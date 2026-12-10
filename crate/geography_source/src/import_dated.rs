use item::set_value;
use toml_edit::Value;

use crate::error::Error;
use crate::import_entry::Entry;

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
	let Some(found) = figure else {
		return Ok(());
	};
	let table = entry.table_mut(name)?;
	set_value(table, "value", found.value);
	set_value(table, "year", Value::from(i64::from(found.year)));
	set_value(table, "source", Value::from(found.source));
	Ok(())
}
