extern crate alloc;

use alloc::collections::BTreeSet;

use item::picture_form_problem;
use store::Store;
use subject::{Error, ItemView, Media};

use crate::field::fields;
use crate::item::{Item, parse_item};
use crate::media::picture_media_name;
use crate::validate::validate;

pub(crate) fn load_all(store: &Store, model: &str) -> Result<Vec<ItemView>, Error> {
	store
		.item_id_list()?
		.iter()
		.map(|id| load_one(store, id, model))
		.collect()
}

fn load_one(store: &Store, id: &str, model: &str) -> Result<ItemView, Error> {
	let text = store.item_text(id)?;
	let item = parse_item(&text).map_err(|error| invalid_item(id, error.to_string()))?;
	let file_set: BTreeSet<String> = store.list(id)?.into_iter().collect();
	let mut problem_list: Vec<String> = validate(&item, id, &file_set)
		.iter()
		.map(ToString::to_string)
		.collect();
	problem_list.extend(picture_form_problem(&text).map(|problem| problem.to_string()));
	if problem_list.is_empty() {
		Ok(view_of(item, text, model))
	} else {
		Err(invalid_item(id, problem_list.join(", ")))
	}
}

fn view_of(item: Item, text: String, model: &str) -> ItemView {
	ItemView {
		field: fields(model, &item),
		media_list: item
			.picture_list
			.iter()
			.map(|picture| Media {
				anki_name: picture_media_name(model, &item.id, picture),
				path: format!("{}/{}", item.id, picture.file),
			})
			.collect(),
		id: item.id,
		tag_list: item.tag_list,
		text,
	}
}

fn invalid_item(id: &str, message: String) -> Error {
	Error::Item {
		id: id.to_owned(),
		message,
	}
}
