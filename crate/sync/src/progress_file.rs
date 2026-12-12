extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt::Display;

use anki::Flag;
use jiff::civil::Date;
use toml_edit::{DocumentMut, Item, Table, Value, value};

use crate::error::Error;
use crate::progress::CardProgress;

const FILE: &str = "progress.toml";
const MASTERED: &str = "mastered";
const FLAG: &str = "flag";
const KEY_LIST: [&str; 6] = [
	FLAG,
	"first_seen",
	"first_mature",
	"mature",
	"reviews",
	"lapses",
];

pub(crate) fn read_mastered(
	progress_text: Option<&str>,
	card_list: &[&str],
) -> Result<Option<Date>, Error> {
	mastered_of(&parse_document(progress_text, card_list)?)
}

fn mastered_of(document: &DocumentMut) -> Result<Option<Date>, Error> {
	document
		.get(MASTERED)
		.map(|item| {
			item.as_datetime()
				.filter(|found| found.time.is_none() && found.offset.is_none())
				.map(ToString::to_string)
				.and_then(|text| text.parse::<Date>().ok())
				.ok_or_else(|| error(&"mastered is not a date"))
		})
		.transpose()
}

pub(crate) fn read_flag(
	progress_text: Option<&str>,
	card_list: &[&str],
) -> Result<BTreeMap<String, Flag>, Error> {
	let document = parse_document(progress_text, card_list)?;
	card_list
		.iter()
		.filter_map(|card| {
			document
				.get(card)
				.and_then(|table| table.get(FLAG))
				.map(|item| flag_of(card, item).map(|flag| ((*card).to_owned(), flag)))
		})
		.collect()
}

fn flag_of(card: &str, item: &Item) -> Result<Flag, Error> {
	let name = item
		.as_str()
		.ok_or_else(|| error(&format!("{FLAG} in [{card}] is not a string")))?;
	Flag::from_name(name).ok_or_else(|| {
		error(&format!(
			"{FLAG} \"{name}\" in [{card}] is not a flag color"
		))
	})
}

pub(crate) fn write_progress(
	progress_text: Option<&str>,
	card: &BTreeMap<&'static str, CardProgress>,
	mastered: Option<Date>,
	card_list: &[&str],
) -> Result<String, Error> {
	let mut document = parse_document(progress_text, card_list)?;
	if mastered_of(&document)? != mastered {
		match mastered {
			Some(date) => set(&mut document, MASTERED, value(date_value(date)?)),
			None => drop(document.remove(MASTERED)),
		}
	}
	for name in card_list.iter().filter(|name| !card.contains_key(*name)) {
		drop(document.remove(name));
	}
	for (name, progress) in card {
		set(&mut document, name, Item::Table(card_table(progress)?));
	}
	Ok(document.to_string())
}

fn parse_document(text: Option<&str>, card_list: &[&str]) -> Result<DocumentMut, Error> {
	let document = text
		.unwrap_or_default()
		.parse::<DocumentMut>()
		.map_err(|source| error(&source))?;
	check_card_table(&document, card_list)?;
	Ok(document)
}

fn check_card_table(document: &DocumentMut, card_list: &[&str]) -> Result<(), Error> {
	if document.get(FLAG).is_some_and(|item| !item.is_table()) {
		return Err(error(
			&"flag belongs in a card table, not above the first [table]",
		));
	}
	let stray = card_list
		.iter()
		.filter_map(|name| document.get(name).and_then(Item::as_table))
		.flat_map(Table::iter)
		.map(|(key, _)| key)
		.find(|key| !KEY_LIST.contains(key));
	match stray {
		Some(MASTERED) => Err(error(&"mastered must be above the first [table]")),
		Some(key) => Err(error(&format!("{key} is not a progress key"))),
		None => Ok(()),
	}
}

fn card_table(progress: &CardProgress) -> Result<Table, Error> {
	let mut table = Table::new();
	if let Some(flag) = progress.flag {
		set(&mut table, FLAG, value(flag.name()));
	}
	if let Some(date) = progress.first_seen {
		set(&mut table, "first_seen", value(date_value(date)?));
	}
	if let Some(date) = progress.first_mature {
		set(&mut table, "first_mature", value(date_value(date)?));
	}
	set(&mut table, "mature", value(progress.mature));
	set(&mut table, "reviews", value(i64::from(progress.reviews)));
	set(&mut table, "lapses", value(i64::from(progress.lapses)));
	Ok(table)
}

fn set(table: &mut Table, key: &str, item: Item) {
	drop(table.insert(key, item));
}

fn date_value(date: Date) -> Result<Value, Error> {
	date.to_string()
		.parse::<toml_edit::Datetime>()
		.map(Value::from)
		.map_err(|source| error(&source))
}

fn error(message: &impl Display) -> Error {
	Error::Parse {
		file: FILE.to_owned(),
		message: message.to_string(),
	}
}
