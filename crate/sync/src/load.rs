use item::{Entry, Item, Store, parse_item, validate};

use crate::error::Error;
use crate::repo_progress::{RepoProgress, load_progress};

#[derive(Clone, Debug)]
pub(crate) struct Loaded {
	pub entry: Entry,
	pub item: Item,
	pub progress: RepoProgress,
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
	let item = parse_item(&text).map_err(|error| item_error(id, error.to_string()))?;
	let image_present = store.read(&format!("{id}/{}", item.image.file))?.is_some();
	let problem_list = validate(&item, id, index, image_present);
	match (
		problem_list.is_empty(),
		index.iter().find(|entry| entry.id == item.id),
	) {
		(true, Some(entry)) => Ok(Loaded {
			entry: entry.clone(),
			item,
			progress: load_progress(store, id)?,
			text,
		}),
		_ => Err(item_error(
			id,
			problem_list
				.iter()
				.map(ToString::to_string)
				.collect::<Vec<_>>()
				.join(", "),
		)),
	}
}

fn item_error(id: &str, message: String) -> Error {
	Error::Item {
		id: id.to_owned(),
		message,
	}
}
