use toml_edit::{DocumentMut, TableLike, Value, table};

use crate::error::Error;
use crate::picture::Picture;
use crate::picture_table::{picture_text_table, write_picture_table};
use crate::set_value::set_value;
use crate::text_field::{Location, TextField};

pub fn write_text(text: &str, field: TextField, value: &str) -> Result<String, Error> {
	let mut document = parse_document(text)?;
	match field.location() {
		Location::Nested(name, key) => write_nested(&mut document, name, key, value)?,
		Location::Picture(slot, key) => {
			set_or_remove(picture_text_table(&mut document, slot)?, key, value);
		}
		Location::Top(key) => set_or_remove(document.as_table_mut(), key, value),
	}
	Ok(document.to_string())
}

pub fn write_picture(text: &str, picture: &Picture) -> Result<String, Error> {
	let mut document = parse_document(text)?;
	write_picture_table(&mut document, picture)?;
	Ok(document.to_string())
}

fn parse_document(text: &str) -> Result<DocumentMut, Error> {
	text.parse().map_err(|error| Error::parse("item", &error))
}

fn write_nested(
	document: &mut DocumentMut,
	name: &str,
	key: &str,
	value: &str,
) -> Result<(), Error> {
	if value.is_empty() && !document.contains_key(name) {
		return Ok(());
	}
	let nested = table_like(document, name)?;
	set_or_remove(nested, key, value);
	if nested.is_empty() {
		let _removed = document.remove(name);
	}
	Ok(())
}

fn table_like<'document>(
	document: &'document mut DocumentMut,
	name: &str,
) -> Result<&'document mut dyn TableLike, Error> {
	document
		.entry(name)
		.or_insert_with(table)
		.as_table_like_mut()
		.ok_or_else(|| Error::parse(name, &"not a table"))
}

fn set_or_remove(target: &mut dyn TableLike, key: &str, value: &str) {
	if value.is_empty() {
		let _removed = target.remove(key);
	} else {
		set_value(target, key, Value::from(value));
	}
}
