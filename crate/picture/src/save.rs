use item::{Picture, PictureKind, Store, write_picture};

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
	let file = format!("{}{}", slot_prefix(slot), fetched.extension);
	let picture = Picture {
		author: fetched.author.clone(),
		caption: String::new(),
		file: file.clone(),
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

fn slot_prefix(slot: u8) -> String {
	format!("picture-{slot}.")
}

fn remove_other_file(store: &Store, id: &str, slot: u8, keep: &str) -> Result<(), Error> {
	let prefix = slot_prefix(slot);
	for name in store.list(id)? {
		if name.starts_with(&prefix) && name != keep {
			store.remove(&format!("{id}/{name}"))?;
		}
	}
	Ok(())
}
