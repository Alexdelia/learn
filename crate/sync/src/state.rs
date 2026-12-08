extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt::Display;
use core::num::ParseIntError;
use core::str::ParseBoolError;

use store::Store;
use tsv::Row;

use crate::error::Error;

const FILE: &str = "sync.tsv";
const ID: &str = "id";
const MASTERED: &str = "mastered";
const MODIFIED: &str = "modified";
const HEADER: [&str; 3] = [ID, MODIFIED, MASTERED];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Seen {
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
	let note = tsv::parse(text, &HEADER)
		.map_err(|error| parse_error(&error))?
		.iter()
		.map(|row| {
			parse_row(row)
				.map_err(|message| parse_error(&format!("line {}: {message}", row.line())))
		})
		.collect::<Result<_, _>>()?;
	Ok(State { note })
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
	Ok((row.cell(ID).to_owned(), Seen { mastered, modified }))
}
