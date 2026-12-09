use geography::{Item, parse_item};
use store::Store;

use crate::error::Error;
use crate::review_entry::{outline_path, review_entry};

pub const REVIEW_FILE: &str = ".cache/geography-review.html";

const PAGE_HEAD: &str = "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>geography review</title>\n<style>\nbody { font-family: sans-serif; margin: 1rem; }\nsection { border-bottom: 1px solid #888; padding: 0.5rem 0; }\n.row { display: flex; flex-wrap: wrap; gap: 1rem; align-items: flex-start; }\nfigure { margin: 0; max-width: 320px; }\nimg { max-width: 320px; height: auto; }\n.warning { color: #b00020; }\n</style>\n</head>\n<body>\n";
const PAGE_TAIL: &str = "</body>\n</html>\n";

pub fn review_page(
	store: &Store,
	id_list: &[String],
	warn: &dyn Fn(&Item) -> Vec<String>,
) -> Result<String, Error> {
	let selected = selected_id_list(store, id_list)?;
	let entry_block = selected
		.iter()
		.map(|id| entry_block(store, id, warn))
		.collect::<Result<String, Error>>()?;
	Ok(format!(
		"{PAGE_HEAD}<h1>geography review ({} entries)</h1>\n{entry_block}{PAGE_TAIL}",
		selected.len()
	))
}

fn entry_block(
	store: &Store,
	id: &str,
	warn: &dyn Fn(&Item) -> Vec<String>,
) -> Result<String, Error> {
	let item = parse_item(&store.item_text(id)?)
		.map_err(|error| Error::Review(format!("{id}: {error}")))?;
	let has_outline = store.read(&outline_path(id))?.is_some();
	Ok(review_entry(&item, &warn(&item), has_outline))
}

fn selected_id_list(store: &Store, id_list: &[String]) -> Result<Vec<String>, Error> {
	let known = store.item_id_list()?;
	if id_list.is_empty() {
		return Ok(known);
	}
	let mut selected: Vec<String> = Vec::new();
	for id in id_list {
		if !known.contains(id) {
			return Err(Error::Review(format!("no entry {id}")));
		}
		if !selected.contains(id) {
			selected.push(id.clone());
		}
	}
	Ok(selected)
}
