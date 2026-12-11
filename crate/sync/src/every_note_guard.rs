extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;

use crate::error::Error;
use crate::subject_scope::Scope;

pub(crate) fn ensure_some_note_left(
	scope_list: &[Scope<'_>],
	note_map_list: &[BTreeMap<String, NoteInfo>],
) -> Result<(), Error> {
	for (scope, note_map) in scope_list.iter().zip(note_map_list) {
		let recorded = &scope.previous.note;
		if !recorded.is_empty() && recorded.keys().all(|id| !note_map.contains_key(id)) {
			return Err(Error::EveryNoteMissing(scope.context.name.dir.to_owned()));
		}
	}
	Ok(())
}
