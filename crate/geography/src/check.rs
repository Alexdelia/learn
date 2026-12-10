extern crate alloc;

use alloc::collections::BTreeSet;

use store::{Error, Store};

use crate::item::{Item, parse_item};
use crate::item_problem::item_problem_list;
use crate::shared_capital::shared_capital_warning_map;
use crate::warning::warning_list;

pub type CheckReport = Vec<(String, Vec<String>, Vec<String>)>;

struct ReadEntry {
	id: String,
	read: Result<ReadItem, String>,
}

struct ReadItem {
	file_set: BTreeSet<String>,
	item: Item,
	text: String,
}

pub fn check_all(store: &Store) -> Result<CheckReport, Error> {
	let read_list: Vec<ReadEntry> = store
		.item_id_list()?
		.into_iter()
		.map(|id| ReadEntry {
			read: read_item(store, &id),
			id,
		})
		.collect();
	let parsed_list: Vec<(&str, &Item)> = read_list
		.iter()
		.filter_map(|entry| Some((entry.id.as_str(), &entry.read.as_ref().ok()?.item)))
		.collect();
	let mut shared_map = shared_capital_warning_map(&parsed_list);
	Ok(read_list
		.into_iter()
		.map(|entry| {
			let (problem_list, mut message_list) = check_one(&entry.id, entry.read);
			message_list.extend(shared_map.remove(&entry.id).unwrap_or_default());
			(entry.id, problem_list, message_list)
		})
		.collect())
}

fn check_one(id: &str, read: Result<ReadItem, String>) -> (Vec<String>, Vec<String>) {
	match read {
		Ok(found) => (
			item_problem_list(&found.item, &found.text, id, &found.file_set),
			warning_list(&found.item)
				.iter()
				.map(ToString::to_string)
				.collect(),
		),
		Err(message) => (vec![message], Vec::new()),
	}
}

fn read_item(store: &Store, id: &str) -> Result<ReadItem, String> {
	let text = store.item_text(id).map_err(|error| error.to_string())?;
	let item = parse_item(&text).map_err(|error| error.to_string())?;
	let file_set = store
		.list(id)
		.map_err(|error| error.to_string())?
		.into_iter()
		.collect();
	Ok(ReadItem {
		file_set,
		item,
		text,
	})
}
