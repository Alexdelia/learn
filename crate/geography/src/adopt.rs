extern crate alloc;

use alloc::collections::BTreeMap;

use html_text::text_from_html;
use store::Store;
use subject::{Adoption, Error};

use crate::entry_seed::entry_seed;
use crate::item::parse_item;

const ADOPTED_HINT: &str = "finish the todo entry in the repo, then learn check";

pub(crate) fn adopt(
	store: &Store,
	field: &BTreeMap<String, String>,
) -> Result<Result<Adoption, String>, Error> {
	let (id, name) = match fields(field) {
		Ok(pair) => pair,
		Err(reason) => return Ok(Err(reason)),
	};
	if let Some(owner) = name_owner(store, &name)? {
		return Ok(Err(format!("official name {name} also used by {owner}")));
	}
	Ok(Ok(Adoption {
		hint: ADOPTED_HINT,
		index_write: None,
		media_list: Vec::new(),
		text: entry_seed(&id, &name).to_string(),
		id,
	}))
}

fn fields(field: &BTreeMap<String, String>) -> Result<(String, String), String> {
	let id = required(field, "id", str::to_owned)?;
	let name = required(field, "name", |html| text_from_html(html).trim().to_owned())?;
	Ok((id, name))
}

fn required(
	field: &BTreeMap<String, String>,
	name: &str,
	read: impl FnOnce(&str) -> String,
) -> Result<String, String> {
	field
		.get(name)
		.map(|html| read(html))
		.filter(|value| !value.is_empty())
		.ok_or_else(|| format!("no {name}"))
}

fn name_owner(store: &Store, name: &str) -> Result<Option<String>, Error> {
	for id in store.item_id_list()? {
		let text = store.item_text(&id)?;
		if parse_item(&text).is_ok_and(|item| item.name.official == name) {
			return Ok(Some(id));
		}
	}
	Ok(None)
}
