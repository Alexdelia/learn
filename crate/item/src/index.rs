use core::fmt::Display;
use core::num::ParseIntError;

use crate::error::Error;
use crate::kind::Kind;

pub(crate) const INDEX_FILE: &str = "index.tsv";
const HEADER: [&str; 6] = ["id", "kind", "name", "symbol", "number", "wikipedia"];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
	pub id: String,
	pub kind: Kind,
	pub name: String,
	pub number: Option<u16>,
	pub symbol: Option<String>,
	pub wikipedia: String,
}

pub fn parse_index(text: &str) -> Result<Vec<Entry>, Error> {
	tsv::parse(text, &HEADER)
		.map_err(|error| Error::parse(INDEX_FILE, &error))?
		.into_iter()
		.enumerate()
		.map(|(index, row)| {
			parse_entry(row).map_err(|message| row_error(index.saturating_add(2), &message))
		})
		.collect()
}

fn row_error(line: usize, message: &impl Display) -> Error {
	Error::parse(INDEX_FILE, &format!("line {line}: {message}"))
}

fn parse_entry(row: Vec<String>) -> Result<Entry, String> {
	let mut cell = row.into_iter();
	let mut next = || cell.next().unwrap_or_default();
	let id = next();
	let kind = next().parse()?;
	let name = next();
	let symbol = non_empty(next());
	let number = parse_number(&next()).map_err(|error| error.to_string())?;
	let wikipedia = next();
	Ok(Entry {
		id,
		kind,
		name,
		number,
		symbol,
		wikipedia,
	})
}

fn non_empty(cell: String) -> Option<String> {
	(!cell.is_empty()).then_some(cell)
}

fn parse_number(cell: &str) -> Result<Option<u16>, ParseIntError> {
	if cell.is_empty() {
		Ok(None)
	} else {
		cell.parse().map(Some)
	}
}
