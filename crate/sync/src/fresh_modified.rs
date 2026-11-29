use anki::Collection;

use crate::error::Error;

pub(crate) fn fresh_modified(collection: &dyn Collection, note: u64) -> Result<i64, Error> {
	Ok(collection
		.notes_info(&[note])?
		.into_iter()
		.next()
		.map_or_default(|found| found.modified))
}
