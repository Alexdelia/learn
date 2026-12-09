extern crate alloc;

use alloc::collections::BTreeSet;

use rank::RankFile;
use store::Store;
use subject::{Error, ItemView, Media, picture_media_list};

use crate::field::field_map;
use crate::item::{Item, parse_item};
use crate::item_problem::item_problem_list;
use crate::outline_media::outline_media_list;

pub(crate) fn load_all(store: &Store, model: &str) -> Result<Vec<ItemView>, Error> {
	let rank = rank::load(store)?;
	store
		.item_id_list()?
		.iter()
		.map(|id| load_one(store, id, model, rank.as_ref()))
		.collect()
}

fn load_one(
	store: &Store,
	id: &str,
	model: &str,
	rank: Option<&RankFile>,
) -> Result<ItemView, Error> {
	let text = store.item_text(id)?;
	let item = parse_item(&text).map_err(|error| invalid_item(id, error.to_string()))?;
	let file_set: BTreeSet<String> = store.list(id)?.into_iter().collect();
	let problem_list = item_problem_list(&item, &text, id, &file_set);
	if problem_list.is_empty() {
		Ok(view_of(item, text, model, rank))
	} else {
		Err(invalid_item(id, problem_list.join(", ")))
	}
}

fn view_of(item: Item, text: String, model: &str, rank: Option<&RankFile>) -> ItemView {
	ItemView {
		field: field_map(model, &item, &rank::label(rank, &item.id, item.kind)),
		media_list: media_list(model, &item),
		id: item.id,
		tag_list: item.tag_list,
		text,
	}
}

fn media_list(model: &str, item: &Item) -> Vec<Media> {
	let mut list = picture_media_list(model, &item.id, &item.picture_list);
	list.extend(outline_media_list(model, &item.id, item.outline.as_ref()));
	list
}

fn invalid_item(id: &str, message: String) -> Error {
	Error::Item {
		id: id.to_owned(),
		message,
	}
}
