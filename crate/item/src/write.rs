use toml_edit::{DocumentMut, Item, TableLike, Value, table};

use crate::error::Error;
use crate::text_field::TextField;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attribution {
	pub author: String,
	pub file: String,
	pub license: String,
	pub source: String,
}

pub fn write_text(text: &str, field: TextField, value: &str) -> Result<String, Error> {
	let mut document = parse_document(text)?;
	let (table_name, key) = field.location();
	match table_name {
		None => set_or_remove(document.as_table_mut(), key, value),
		Some(name) => write_nested(&mut document, name, key, value)?,
	}
	Ok(document.to_string())
}

pub fn write_attribution(text: &str, attribution: &Attribution) -> Result<String, Error> {
	let mut document = parse_document(text)?;
	let image = table_like(&mut document, "image")?;
	set_value(image, "file", &attribution.file);
	if !image.contains_key("caption") {
		set_value(image, "caption", "");
	}
	set_value(image, "source", &attribution.source);
	set_value(image, "author", &attribution.author);
	set_value(image, "license", &attribution.license);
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
		set_value(target, key, value);
	}
}

fn set_value(target: &mut dyn TableLike, key: &str, value: &str) {
	let mut new_value = Value::from(value);
	if let Some(old_value) = target.get(key).and_then(Item::as_value) {
		*new_value.decor_mut() = old_value.decor().clone();
	}
	let _replaced = target.insert(key, Item::Value(new_value));
}
