use anki::Collection;
use subject::SubjectName;

use crate::error::Error;
use crate::note_key::note_key;

pub(crate) fn leech_list(
	collection: &dyn Collection,
	name_list: &[SubjectName],
) -> Result<Vec<String>, Error> {
	let mut leech = Vec::new();
	for name in name_list {
		let query = format!("deck:\"{}\" tag:leech", name.deck);
		let note_list = collection.notes_info(&collection.find_notes(&query)?)?;
		leech.extend(note_list.iter().map(note_key));
	}
	Ok(leech)
}
