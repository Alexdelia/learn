use item::{Picture, PictureKind, picture_file_prefix, write_picture};
use store::Store;

use crate::commons::Fetched;
use crate::error::Error;

pub fn save(
	store: &Store,
	id: &str,
	slot: u8,
	kind: PictureKind,
	fetched: &Fetched,
) -> Result<String, Error> {
	let text = store.item_text(id)?;
	let file = format!("{}{}", picture_file_prefix(slot), fetched.extension);
	let picture = Picture {
		author: fetched.author.clone(),
		caption: String::new(),
		description: String::new(),
		file: file.clone(),
		framing: None,
		kind,
		license: fetched.license.clone(),
		slot,
		source: fetched.source.clone(),
	};
	let written = write_picture(&text, &picture)?;
	store.write(&format!("{id}/{file}"), &fetched.bytes)?;
	store.write_item_text(id, &written)?;
	remove_other_file(store, id, slot, &file)?;
	Ok(file)
}

fn remove_other_file(store: &Store, id: &str, slot: u8, keep: &str) -> Result<(), Error> {
	let prefix = picture_file_prefix(slot);
	for name in store.list(id)? {
		if name.starts_with(&prefix) && name != keep {
			store.remove(&format!("{id}/{name}"))?;
		}
	}
	Ok(())
}
