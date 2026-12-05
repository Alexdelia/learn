use anki::Collection;

use crate::error::Error;
use crate::note_key::note_key;
use crate::step::DECK;

pub(crate) fn leech_list(collection: &dyn Collection) -> Result<Vec<String>, Error> {
	let query = format!("deck:\"{DECK}\" tag:leech");
	let note_list = collection.notes_info(&collection.find_notes(&query)?)?;
	Ok(note_list.iter().map(note_key).collect())
}
