extern crate alloc;

use alloc::collections::BTreeMap;

use jiff::civil::Date;
use serde_json::Value;
use store::Store;
use toml_edit::{DocumentMut, Item, Table};

use crate::error::Error;
use crate::section::{Section, SettingMap};
use crate::toml_value::to_toml_value;

const BASE_FILE: &str = "anki/synced.toml";
const LAST_FIT: &str = "last_fit";

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Base {
	pub last_fit: Option<Date>,
	pub setting: SettingMap,
}

pub fn load_base(store: &Store) -> Result<Base, Error> {
	store
		.read_text(BASE_FILE)?
		.map_or_else(|| Ok(Base::default()), |text| parse_base(&text))
}

pub fn save_base(store: &Store, base: &Base) -> Result<(), Error> {
	let mut document = DocumentMut::new();
	if let Some(date) = base.last_fit {
		let _previous = document.insert(LAST_FIT, toml_edit::value(date.to_string()));
	}
	for (path, section) in &base.setting {
		let table = section_table(section)?;
		if !table.is_empty() {
			let _previous = document.insert(path, Item::Table(table));
		}
	}
	Ok(store.write(BASE_FILE, document.to_string().as_bytes())?)
}

fn parse_base(text: &str) -> Result<Base, Error> {
	let mut entry_map: BTreeMap<String, Value> =
		toml::from_str(text).map_err(|error| Error::parse(BASE_FILE, &error))?;
	let last_fit = entry_map
		.remove(LAST_FIT)
		.map(|value| parse_last_fit(&value))
		.transpose()?;
	let setting = entry_map
		.into_iter()
		.map(|(path, value)| parse_section(&path, value).map(|section| (path, section)))
		.collect::<Result<_, _>>()?;
	Ok(Base { last_fit, setting })
}

fn parse_last_fit(value: &Value) -> Result<Date, Error> {
	value
		.as_str()
		.and_then(|text| text.parse().ok())
		.ok_or_else(|| Error::parse(BASE_FILE, &format!("{LAST_FIT}: not a date")))
}

fn parse_section(path: &str, value: Value) -> Result<Section, Error> {
	match value {
		Value::Object(entry_map) => Ok(entry_map.into_iter().collect()),
		Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
			Err(Error::parse(BASE_FILE, &format!("{path}: not a table")))
		}
	}
}

fn section_table(section: &Section) -> Result<Table, Error> {
	let mut table = Table::new();
	for (key, value) in section {
		if let Some(converted) = to_toml_value(key, value)? {
			let _previous = table.insert(key, Item::Value(converted));
		}
	}
	Ok(table)
}
