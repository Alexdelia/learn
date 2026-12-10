use toml_edit::{DocumentMut, Item, Table, TableLike, table};

use crate::entry_seed::entry_seed;
use crate::error::Error;
use crate::row_label::row_label;
use crate::wikidata_row::WikidataRow;

pub(crate) struct Entry<'row> {
	pub document: DocumentMut,
	pub id: String,
	pub original: Option<String>,
	pub row: Option<&'row WikidataRow>,
}

impl<'row> Entry<'row> {
	pub(crate) fn alpha_2(&self) -> Option<&str> {
		self.code_text("alpha_2")
	}

	pub(crate) fn alpha_3(&self) -> Option<&str> {
		self.code_text("alpha_3")
	}

	fn code_text(&self, key: &str) -> Option<&str> {
		self.document
			.get("code")
			.and_then(Item::as_table_like)
			.and_then(|code| code.get(key))
			.and_then(Item::as_str)
	}

	pub(crate) fn existing(id: String, text: String) -> Result<Self, Error> {
		let document = text
			.parse()
			.map_err(|error: toml_edit::TomlError| Error::Entry {
				id: id.clone(),
				message: error.to_string(),
			})?;
		Ok(Self {
			document,
			id,
			original: Some(text),
			row: None,
		})
	}

	pub(crate) fn has_picture_slot(&self, slot: i64) -> bool {
		self.document
			.get("picture")
			.and_then(Item::as_array_of_tables)
			.is_some_and(|picture_list| {
				picture_list
					.iter()
					.any(|picture| picture.get("slot").and_then(Item::as_integer) == Some(slot))
			})
	}

	pub(crate) fn problem(&self, message: &str) -> Error {
		Error::Entry {
			id: self.id.clone(),
			message: message.to_owned(),
		}
	}

	pub(crate) fn replace_table(&mut self, name: &str, mut replacement: Table) {
		if let Some(old) = self.document.get(name).and_then(Item::as_table) {
			replacement.set_position(old.position());
			*replacement.decor_mut() = old.decor().clone();
		}
		let _previous = self.document.insert(name, Item::Table(replacement));
	}

	pub(crate) fn seeded(id: String, row: &'row WikidataRow) -> Self {
		Self {
			document: entry_seed(&id, row_label(row)),
			id,
			original: None,
			row: Some(row),
		}
	}

	pub(crate) fn table_mut(&mut self, name: &str) -> Result<&mut dyn TableLike, Error> {
		self.document
			.entry(name)
			.or_insert_with(table)
			.as_table_like_mut()
			.ok_or_else(|| Error::Entry {
				id: self.id.clone(),
				message: format!("{name}: not a table"),
			})
	}
}
