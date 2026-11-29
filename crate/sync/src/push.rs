use std::ffi::OsStr;
use std::path::Path;

use anki::Collection;
use item::{Item, Store};

use crate::error::Error;
use crate::note::media_name;

pub(crate) fn media_file(item: &Item) -> String {
	let extension = Path::new(&item.image.file)
		.extension()
		.and_then(OsStr::to_str)
		.unwrap_or_default();
	media_name(&item.id, extension)
}

pub(crate) fn push_media(
	collection: &dyn Collection,
	store: &Store,
	item: &Item,
) -> Result<(), Error> {
	let path = format!("{}/{}", item.id, item.image.file);
	let bytes = store.read(&path)?.ok_or(Error::MissingFile(path))?;
	let name = media_file(item);
	if collection.retrieve_media_file(&name)?.as_deref() == Some(bytes.as_slice()) {
		return Ok(());
	}
	Ok(collection.store_media_file(&name, &bytes)?)
}
