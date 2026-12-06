use anki::Collection;

use crate::error::Error;

pub(crate) fn first_sync(collection: &dyn Collection) -> Result<bool, Error> {
	let error = match collection.sync() {
		Ok(()) => return Ok(false),
		Err(error) => error,
	};
	if matches!(error, anki::Error::FullSyncNeeded(_)) && collection.has_unsynced_schema_change()? {
		collection.sync_with_upload()?;
		return Ok(true);
	}
	Err(error.into())
}

pub(crate) fn final_sync(collection: &dyn Collection, appended: bool) -> Result<(), Error> {
	if appended {
		collection.sync_with_upload()
	} else {
		collection.sync()
	}
	.map_err(Error::from)
}
