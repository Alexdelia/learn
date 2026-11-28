use item::{Attribution, Store, write_attribution};

use crate::commons::Fetched;
use crate::error::Error;

const IMAGE_PREFIX: &str = "image.";
const ITEM_FILE: &str = "item.toml";

pub fn save(store: &Store, id: &str, fetched: &Fetched) -> Result<(), Error> {
	let Some(bytes) = store.read(&format!("{id}/{ITEM_FILE}"))? else {
		return Err(Error::NoItem(id.to_owned()));
	};
	let file = format!("{IMAGE_PREFIX}{}", fetched.extension);
	let attribution = Attribution {
		author: fetched.author.clone(),
		file: file.clone(),
		license: fetched.license.clone(),
		source: fetched.source.clone(),
	};
	let text = String::from_utf8(bytes)
		.map_err(|_invalid| Error::Decode(format!("{id}/{ITEM_FILE}: not valid UTF-8")))?;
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
