extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;
use core::cmp::Ordering;

use store::Store;
use subject::Error;
use tsv::Row;

pub(crate) const ORDER_FILE: &str = "order.tsv";
const CARD: &str = "card";
const ID: &str = "id";
const POSITION: &str = "position";
const HEADER: [&str; 3] = [ID, CARD, POSITION];

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CardKey {
	pub card: String,
	pub id: String,
}

impl Ord for CardKey {
	fn cmp(&self, other: &Self) -> Ordering {
		self.id
			.cmp(&other.id)
			.then_with(|| self.card.cmp(&other.card))
	}
}

impl PartialOrd for CardKey {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct OrderFile {
	pub position_map: BTreeMap<CardKey, u32>,
}

pub(crate) fn parse(text: &str) -> Result<OrderFile, Error> {
	let row_list = tsv::parse(text, &HEADER).map_err(|error| parse_error(&error))?;
	let mut position_map = BTreeMap::new();
	for row in &row_list {
		let (key, position) = parse_row(row)?;
		match position_map.entry(key) {
			Entry::Vacant(slot) => {
				let _position = slot.insert(position);
			}
			Entry::Occupied(taken) => {
				let duplicate = taken.key();
				return Err(parse_error(&format!(
					"line {}: duplicate {}/{}",
					row.line(),
					duplicate.id,
					duplicate.card
				)));
			}
		}
	}
	Ok(OrderFile { position_map })
}

pub(crate) fn read(store: &Store) -> Result<OrderFile, Error> {
	store
		.read_text(ORDER_FILE)?
		.map_or_else(|| Ok(OrderFile::default()), |text| parse(&text))
}

pub(crate) fn render(file: &OrderFile) -> Result<String, Error> {
	let mut entry_list: Vec<(&CardKey, &u32)> = file.position_map.iter().collect();
	entry_list.sort_by_key(|entry| (*entry.1, entry.0));
	let row_list: Vec<Vec<String>> = entry_list
		.into_iter()
		.map(|entry| {
			vec![
				entry.0.id.clone(),
				entry.0.card.clone(),
				entry.1.to_string(),
			]
		})
		.collect();
	tsv::render(&HEADER, &row_list).map_err(|error| parse_error(&error))
}

fn parse_row(row: &Row) -> Result<(CardKey, u32), Error> {
	let position = row
		.cell(POSITION)
		.parse()
		.map_err(|error| parse_error(&format!("line {}: {POSITION}: {error}", row.line())))?;
	let key = CardKey {
		id: row.cell(ID).to_owned(),
		card: row.cell(CARD).to_owned(),
	};
	Ok((key, position))
}

fn parse_error(message: &dyn ToString) -> Error {
	Error::Parse {
		file: ORDER_FILE.to_owned(),
		message: message.to_string(),
	}
}
