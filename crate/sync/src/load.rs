use item::{Entry, Item, Store, parse_item, validate};

use crate::error::Error;

#[derive(Clone, Debug)]
pub(crate) struct Loaded {
	pub entry: Entry,
	pub item: Item,
	pub text: String,
}

pub(crate) fn load_all(store: &Store) -> Result<Vec<Loaded>, Error> {
	let index = store.index()?;
	store
		.item_id_list()?
		.iter()
		.map(|id| load_one(store, &index, id))
		.collect()
}

fn load_one(store: &Store, index: &[Entry], id: &str) -> Result<Loaded, Error> {
	let text = store.item_text(id)?;
	let item = parse_item(&text)?;
	let image_present = store.read(&format!("{id}/{}", item.image.file))?.is_some();
	let problem_list = validate(&item, id, index, image_present);
	match (
		problem_list.is_empty(),
		index.iter().find(|entry| entry.id == item.id),
	) {
		(true, Some(entry)) => Ok(Loaded {
			entry: entry.clone(),
			item,
			text,
		}),
		_ => Err(Error::Item {
			id: id.to_owned(),
			message: problem_list
				.iter()
				.map(ToString::to_string)
				.collect::<Vec<_>>()
				.join(", "),
		}),
	}
}
