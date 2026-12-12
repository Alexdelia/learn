extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt::Display;
use core::num::ParseIntError;
use core::str::ParseBoolError;

use anki::Flag;
use store::Store;
use tsv::Row;

use crate::error::Error;
use crate::state_flag::{parse_flag_cell, render_flag_cell};

const FILE: &str = "sync.tsv";
const ID: &str = "id";
const MASTERED: &str = "mastered";
const MODIFIED: &str = "modified";
const FLAG: &str = "flag";
const HEADER: [&str; 4] = [ID, MODIFIED, MASTERED, FLAG];
const HEADER_WITHOUT_FLAG: [&str; 3] = [ID, MODIFIED, MASTERED];

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Seen {
	pub flag: BTreeMap<String, Flag>,
	pub mastered: bool,
	pub modified: i64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct State {
	pub note: BTreeMap<String, Seen>,
}

pub(crate) fn load_state(store: &Store) -> Result<State, Error> {
	store
		.read_text(FILE)?
		.map_or_else(|| Ok(State::default()), |text| parse_state(&text))
}

pub(crate) fn parse_state(text: &str) -> Result<State, Error> {
	let row_list = tsv::parse(text, header_of(text)).map_err(|error| parse_error(&error))?;
	let note = row_list
		.iter()
		.map(|row| {
			parse_row(row)
				.map_err(|message| parse_error(&format!("line {}: {message}", row.line())))
		})
		.collect::<Result<_, _>>()?;
	Ok(State { note })
}

fn header_of(text: &str) -> &'static [&'static str] {
	if text.lines().next() == Some(HEADER_WITHOUT_FLAG.join("\t").as_str()) {
		&HEADER_WITHOUT_FLAG
	} else {
		&HEADER
	}
}

pub(crate) fn render_state(state: &State) -> Result<String, Error> {
	let row_list: Vec<Vec<String>> = state
		.note
		.iter()
		.map(|(id, seen)| {
			vec![
				id.clone(),
				seen.modified.to_string(),
				seen.mastered.to_string(),
				render_flag_cell(&seen.flag),
			]
		})
		.collect();
	tsv::render(&HEADER, &row_list).map_err(|error| parse_error(&error))
}

pub(crate) fn save_state(store: &Store, state: &State) -> Result<(), Error> {
	let text = render_state(state)?;
	store.write(FILE, text.as_bytes()).map_err(Error::from)
}

fn parse_error(message: &impl Display) -> Error {
	Error::Parse {
		file: FILE.to_owned(),
		message: message.to_string(),
	}
}

fn parse_row(row: &Row) -> Result<(String, Seen), String> {
	let modified = row
		.cell(MODIFIED)
		.parse()
		.map_err(|error: ParseIntError| format!("modified: {error}"))?;
	let mastered = row
		.cell(MASTERED)
		.parse()
		.map_err(|error: ParseBoolError| format!("mastered: {error}"))?;
	let flag = parse_flag_cell(row.cell(FLAG))?;
	Ok((
		row.cell(ID).to_owned(),
		Seen {
			flag,
			mastered,
			modified,
		},
	))
}
