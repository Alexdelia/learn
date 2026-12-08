extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Collection, NoteInfo};
use subject::SubjectName;

use crate::error::Error;
use crate::note_key::note_key;

pub(crate) fn note_by_id(
	collection: &dyn Collection,
	name: &SubjectName,
) -> Result<BTreeMap<String, NoteInfo>, Error> {
	let query = format!("note:{}", name.model);
	let note_list = collection.notes_info(&collection.find_notes(&query)?)?;
	let key_list: Vec<String> = note_list.iter().map(note_key).collect();
	for key in &key_list {
		let count = key_list.iter().filter(|other| *other == key).count();
		if count > 1 {
			return Err(Error::DuplicateNote {
				count,
				id: key.clone(),
			});
		}
	}
	Ok(key_list.into_iter().zip(note_list).collect())
}
