use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, Value};

use crate::error::Error;
use crate::picture::Picture;
use crate::set_value::set_value;

const PICTURE_KEY: &str = "picture";

pub(crate) fn picture_text_table(
	document: &mut DocumentMut,
	slot: u8,
) -> Result<&mut Table, Error> {
	picture_array(document)?
		.iter_mut()
		.find(|table| slot_of(table) == Some(i64::from(slot)))
		.ok_or_else(|| Error::parse(&format!("{PICTURE_KEY} {slot}"), &"no such slot"))
}

pub(crate) fn write_picture_table(
	document: &mut DocumentMut,
	picture: &Picture,
) -> Result<(), Error> {
	let array = picture_array(document)?;
	let slot = Some(i64::from(picture.slot));
	if let Some(found) = array.iter_mut().find(|table| slot_of(table) == slot) {
		fill(found, picture);
	} else {
		let mut added = Table::new();
		fill(&mut added, picture);
		array.push(added);
	}
	sort_by_slot(array);
	Ok(())
}

fn picture_array(document: &mut DocumentMut) -> Result<&mut ArrayOfTables, Error> {
	document
		.entry(PICTURE_KEY)
		.or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()))
		.as_array_of_tables_mut()
		.ok_or_else(|| Error::parse(PICTURE_KEY, &"not an array of tables"))
}

fn slot_of(table: &Table) -> Option<i64> {
	table.get("slot").and_then(Item::as_integer)
}

fn fill(table: &mut Table, picture: &Picture) {
	set_value(table, "slot", Value::from(i64::from(picture.slot)));
	set_value(table, "kind", Value::from(picture.kind.to_string()));
	set_value(table, "file", Value::from(picture.file.as_str()));
	if !picture.caption.is_empty() || !table.contains_key("caption") {
		set_value(table, "caption", Value::from(picture.caption.as_str()));
	}
	if !picture.description.is_empty() {
		set_value(
			table,
			"description",
			Value::from(picture.description.as_str()),
		);
	}
	if let Some(framing) = picture.framing {
		set_value(table, "framing", Value::from(framing.to_string()));
	}
	set_value(table, "source", Value::from(picture.source.as_str()));
	set_value(table, "author", Value::from(picture.author.as_str()));
	set_value(table, "license", Value::from(picture.license.as_str()));
}

fn sort_by_slot(array: &mut ArrayOfTables) {
	let mut table_list: Vec<Table> = array.iter().cloned().collect();
	let position = table_list.iter().filter_map(Table::position).min();
	table_list.sort_by_key(slot_of);
	array.clear();
	for mut table in table_list {
		table.set_position(position);
		array.push(table);
	}
}
