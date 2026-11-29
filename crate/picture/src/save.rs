use item::{Attribution, Store, write_attribution};

use crate::commons::Fetched;
use crate::error::Error;

const IMAGE_PREFIX: &str = "image.";

pub fn save(store: &Store, id: &str, fetched: &Fetched) -> Result<(), Error> {
	let text = store.item_text(id)?;
	let file = format!("{IMAGE_PREFIX}{}", fetched.extension);
	let attribution = Attribution {
		author: fetched.author.clone(),
		file: file.clone(),
		license: fetched.license.clone(),
		source: fetched.source.clone(),
	};
	let written = write_attribution(&text, &attribution)?;
	store.write(&format!("{id}/{file}"), &fetched.bytes)?;
	store.write_item_text(id, &written)?;
	remove_other_image(store, id, &file)
}

fn remove_other_image(store: &Store, id: &str, keep: &str) -> Result<(), Error> {
	for name in store.list(id)? {
		if name.starts_with(IMAGE_PREFIX) && name != keep {
			store.remove(&format!("{id}/{name}"))?;
		}
	}
	Ok(())
}
