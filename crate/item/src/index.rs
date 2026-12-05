use core::fmt::Display;
use core::num::ParseIntError;

use tsv::Row;

use crate::error::Error;
use crate::kind::Kind;

pub(crate) const INDEX_FILE: &str = "index.tsv";
const ID: &str = "id";
const KIND: &str = "kind";
const NAME: &str = "name";
const NUMBER: &str = "number";
const SYMBOL: &str = "symbol";
const WIKIPEDIA: &str = "wikipedia";
pub(crate) const HEADER: [&str; 6] = [ID, KIND, NAME, SYMBOL, NUMBER, WIKIPEDIA];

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
		.iter()
		.map(|row| parse_entry(row).map_err(|message| row_error(row.line(), &message)))
		.collect()
}

fn row_error(line: usize, message: &impl Display) -> Error {
	Error::parse(INDEX_FILE, &format!("line {line}: {message}"))
}

fn parse_entry(row: &Row) -> Result<Entry, String> {
	Ok(Entry {
		id: row.cell(ID).to_owned(),
		kind: row.cell(KIND).parse()?,
		name: row.cell(NAME).to_owned(),
		number: parse_number(row.cell(NUMBER)).map_err(|error| error.to_string())?,
		symbol: non_empty(row.cell(SYMBOL)),
		wikipedia: row.cell(WIKIPEDIA).to_owned(),
	})
}

fn non_empty(cell: &str) -> Option<String> {
	(!cell.is_empty()).then(|| cell.to_owned())
}

fn parse_number(cell: &str) -> Result<Option<u16>, ParseIntError> {
	if cell.is_empty() {
		Ok(None)
	} else {
		cell.parse().map(Some)
	}
}
