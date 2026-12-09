extern crate alloc;

use alloc::collections::BTreeSet;

use store::{Error, Store};

use crate::item::{Item, parse_item};
use crate::item_problem::item_problem_list;
use crate::warning::warning_list;

pub type CheckReport = Vec<(String, Vec<String>, Vec<String>)>;

pub fn check_all(store: &Store) -> Result<CheckReport, Error> {
	Ok(store
		.item_id_list()?
		.into_iter()
		.map(|id| {
			let (problem_list, message_list) = check_one(store, &id);
			(id, problem_list, message_list)
		})
		.collect())
}

fn check_one(store: &Store, id: &str) -> (Vec<String>, Vec<String>) {
	match read_item(store, id) {
		Ok((item, text, file_set)) => (
			item_problem_list(&item, &text, id, &file_set),
			warning_list(&item)
				.iter()
				.map(ToString::to_string)
				.collect(),
		),
		Err(message) => (vec![message], Vec::new()),
	}
}

fn read_item(store: &Store, id: &str) -> Result<(Item, String, BTreeSet<String>), String> {
	let text = store.item_text(id).map_err(|error| error.to_string())?;
	let item = parse_item(&text).map_err(|error| error.to_string())?;
	let file_set = store
		.list(id)
		.map_err(|error| error.to_string())?
		.into_iter()
		.collect();
	Ok((item, text, file_set))
}
