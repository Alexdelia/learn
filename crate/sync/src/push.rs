use anki::Collection;
use store::Store;
use subject::Media;

use crate::error::Error;

pub(crate) fn push_media(
	collection: &dyn Collection,
	store: &Store,
	media_list: &[Media],
) -> Result<(), Error> {
	media_list
		.iter()
		.try_for_each(|media| push_one(collection, store, media))
}

fn push_one(collection: &dyn Collection, store: &Store, media: &Media) -> Result<(), Error> {
	let bytes = store
		.read(&media.path)?
		.ok_or_else(|| subject::Error::MissingFile(media.path.clone()))?;
	if collection.retrieve_media_file(&media.anki_name)?.as_deref() == Some(bytes.as_slice()) {
		return Ok(());
	}
	Ok(collection.store_media_file(&media.anki_name, &bytes)?)
}
