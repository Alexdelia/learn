use store::Store;
use subject::Error;

use crate::item::{Item, parse_item};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RankInput {
	pub entry_list: Vec<rank::Entry>,
	pub skipped_id_list: Vec<String>,
}

pub fn rank_input(store: &Store) -> Result<RankInput, Error> {
	let mut input = RankInput::default();
	for dir_id in store.item_id_list()? {
		let item = read_item(store, &dir_id)?;
		match item.wikipedia {
			Some(wikipedia) => input.entry_list.push(rank::Entry {
				id: item.id,
				kind: item.kind.to_string(),
				wikipedia,
			}),
			None => input.skipped_id_list.push(item.id),
		}
	}
	Ok(input)
}

fn read_item(store: &Store, id: &str) -> Result<Item, Error> {
	parse_item(&store.item_text(id)?).map_err(|error| Error::Item {
		id: id.to_owned(),
		message: error.to_string(),
	})
}
