use anki::Collection;
use item::{Item, Picture};
use store::Store;

use crate::error::Error;
use crate::note::picture_media_name;

pub(crate) fn push_media(
	collection: &dyn Collection,
	store: &Store,
	item: &Item,
	model: &str,
) -> Result<(), Error> {
	item.picture_list
		.iter()
		.try_for_each(|picture| push_picture(collection, store, &item.id, picture, model))
}

fn push_picture(
	collection: &dyn Collection,
	store: &Store,
	id: &str,
	picture: &Picture,
	model: &str,
) -> Result<(), Error> {
	let path = format!("{id}/{}", picture.file);
	let bytes = store.read(&path)?.ok_or(Error::MissingFile(path))?;
	let name = picture_media_name(model, id, picture);
	if collection.retrieve_media_file(&name)?.as_deref() == Some(bytes.as_slice()) {
		return Ok(());
	}
	Ok(collection.store_media_file(&name, &bytes)?)
}
