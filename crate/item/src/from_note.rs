extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt::Display;
use core::str::FromStr;

use html_text::text_from_html;
use toml_edit::{Array, DocumentMut, value};

use crate::error::Error;
use crate::index::Entry;
use crate::note_picture::{NotePicture, note_picture_list};
use crate::picture::Picture;
use crate::text_field::TextField;
use crate::write::{write_picture, write_text};

enum Edit<'item> {
	Picture(&'item Picture),
	Text(&'item TextField),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NoteItem {
	pub entry: Entry,
	pub picture_list: Vec<NotePicture>,
	pub text: String,
}

pub fn item_from_note(field: &BTreeMap<String, String>) -> Result<NoteItem, Error> {
	let entry = index_entry_from_note(field)?;
	let picture_list = note_picture_list(field)?;
	let text = item_text(field, &entry, &picture_list)?;
	Ok(NoteItem {
		entry,
		picture_list,
		text,
	})
}

fn index_entry_from_note(field: &BTreeMap<String, String>) -> Result<Entry, Error> {
	Ok(Entry {
		id: text_of(field, "id"),
		kind: parsed(field, "kind")?,
		name: text_of(field, "name"),
		number: non_empty(text_of(field, "number"))
			.map(|number| parsed_text("number", &number))
			.transpose()?,
		symbol: non_empty(text_of(field, "symbol")),
		wikipedia: String::new(),
	})
}

fn item_text(
	field: &BTreeMap<String, String>,
	entry: &Entry,
	note_picture_list: &[NotePicture],
) -> Result<String, Error> {
	let picture_list = note_picture_list
		.iter()
		.map(|found| picture(field, found))
		.collect::<Result<Vec<_>, _>>()?;
	let text_edit_list = TextField::ALL
		.iter()
		.filter(|text_field| !matches!(text_field, TextField::Name | TextField::Caption(_)))
		.map(Edit::Text);
	text_edit_list
		.chain(picture_list.iter().map(Edit::Picture))
		.try_fold(identity_text(entry, field), |text, edit| match edit {
			Edit::Picture(picture) => write_picture(&text, picture),
			Edit::Text(text_field) => {
				write_text(&text, *text_field, &text_of(field, &text_field.note_name()))
			}
		})
}

fn identity_text(entry: &Entry, field: &BTreeMap<String, String>) -> String {
	let mut document = DocumentMut::new();
	let _id = document.insert("id", value(entry.id.as_str()));
	let _kind = document.insert("kind", value(entry.kind.to_string()));
	let _name = document.insert("name", value(entry.name.as_str()));
	if let Some(symbol) = entry.symbol.as_deref() {
		let _symbol = document.insert("symbol", value(symbol));
	}
	if let Some(number) = entry.number {
		let _number = document.insert("number", value(i64::from(number)));
	}
	if !text_of(field, "radioactive").is_empty() {
		let _radioactive = document.insert("radioactive", value(true));
	}
	let _sources = document.insert("sources", value(Array::new()));
	document.to_string()
}

fn picture(field: &BTreeMap<String, String>, found: &NotePicture) -> Result<Picture, Error> {
	Ok(Picture {
		author: String::new(),
		caption: text_of(field, &format!("caption_{}", found.slot)),
		description: String::new(),
		file: found.file.clone(),
		framing: None,
		kind: parsed(field, &format!("picture_kind_{}", found.slot))?,
		license: String::new(),
		slot: found.slot,
		source: String::new(),
	})
}

fn text_of(field: &BTreeMap<String, String>, key: &str) -> String {
	field
		.get(key)
		.map_or_default(|html| text_from_html(html).trim().to_owned())
}

fn non_empty(text: String) -> Option<String> {
	(!text.is_empty()).then_some(text)
}

fn parsed<T>(field: &BTreeMap<String, String>, key: &str) -> Result<T, Error>
where
	T: FromStr,
	T::Err: Display,
{
	parsed_text(key, &text_of(field, key))
}

fn parsed_text<T>(key: &str, text: &str) -> Result<T, Error>
where
	T: FromStr,
	T::Err: Display,
{
	text.parse().map_err(|error| Error::parse(key, &error))
}
