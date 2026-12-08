extern crate alloc;

use alloc::collections::BTreeSet;

use item::{Entry, Item, parse_item, picture_form_problem, read_index, validate};
use rank::RankFile;
use store::Store;
use subject::{Error, ItemView, Media};

use crate::note::{fields, picture_media_name};
use crate::rank_label::rank_label;
use crate::subject_error::subject_error;

struct Loaded {
	entry: Entry,
	item: Item,
	text: String,
}

pub(crate) fn load_all(store: &Store, model: &str) -> Result<Vec<ItemView>, Error> {
	let index = read_index(store).map_err(subject_error)?;
	let loaded_list = store
		.item_id_list()?
		.iter()
		.map(|id| load_one(store, &index, id))
		.collect::<Result<Vec<Loaded>, Error>>()?;
	let rank = rank::load(store).map_err(|error| Error::Load(error.to_string()))?;
	Ok(loaded_list
		.into_iter()
		.map(|loaded| view_of(loaded, rank.as_ref(), model))
		.collect())
}

fn load_one(store: &Store, index: &[Entry], id: &str) -> Result<Loaded, Error> {
	let text = store.item_text(id)?;
	let item = parse_item(&text).map_err(|error| invalid_item(id, error.to_string()))?;
	let file_set: BTreeSet<String> = store.list(id)?.into_iter().collect();
	let mut problem_list = validate(&item, id, index, &file_set);
	problem_list.extend(picture_form_problem(&text));
	match (
		problem_list.is_empty(),
		index.iter().find(|entry| entry.id == item.id),
	) {
		(true, Some(entry)) => Ok(Loaded {
			entry: entry.clone(),
			item,
			text,
		}),
		_ => Err(invalid_item(
			id,
			problem_list
				.iter()
				.map(ToString::to_string)
				.collect::<Vec<_>>()
				.join(", "),
		)),
	}
}

fn view_of(loaded: Loaded, rank: Option<&RankFile>, model: &str) -> ItemView {
	let Loaded { entry, item, text } = loaded;
	ItemView {
		field: fields(&item, &entry, &rank_label(rank, &item.id, item.kind), model),
		media_list: item
			.picture_list
			.iter()
			.map(|picture| Media {
				anki_name: picture_media_name(model, &item.id, picture),
				path: format!("{}/{}", item.id, picture.file),
			})
			.collect(),
		id: item.id,
		tag_list: item.tags,
		text,
	}
}

fn invalid_item(id: &str, message: String) -> Error {
	Error::Item {
		id: id.to_owned(),
		message,
	}
}
