extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt::Display;
use core::num::ParseIntError;
use core::str::ParseBoolError;

use item::Store;

use crate::error::Error;

const FILE: &str = "sync.tsv";
const HEADER: [&str; 3] = ["id", "modified", "mastered"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Seen {
	pub mastered: bool,
	pub modified: i64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct State {
	pub note: BTreeMap<String, Seen>,
}

pub(crate) fn load_state(store: &Store) -> Result<State, Error> {
	store.read(FILE)?.map_or_else(
		|| Ok(State::default()),
		|bytes| parse_state(&String::from_utf8_lossy(&bytes)),
	)
}

pub(crate) fn parse_state(text: &str) -> Result<State, Error> {
	let note = tsv::parse(text, &HEADER)
		.map_err(|error| parse_error(&error))?
		.into_iter()
		.enumerate()
		.map(|(index, row)| {
			parse_row(row).map_err(|message| {
				parse_error(&format!("line {}: {message}", index.saturating_add(2)))
			})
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

fn parse_row(row: Vec<String>) -> Result<(String, Seen), String> {
	let mut cell = row.into_iter();
	let mut next = || cell.next().unwrap_or_default();
	let id = next();
	let modified = next()
		.parse()
		.map_err(|error: ParseIntError| format!("modified: {error}"))?;
	let mastered = next()
		.parse()
		.map_err(|error: ParseBoolError| format!("mastered: {error}"))?;
	Ok((id, Seen { mastered, modified }))
}
