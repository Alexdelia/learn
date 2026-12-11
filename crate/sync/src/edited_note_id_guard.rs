extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use html_text::text_from_html;

use crate::error::Error;
use crate::subject_scope::Scope;

pub(crate) fn ensure_no_edited_note_id(
	scope_list: &[Scope<'_>],
	note_map_list: &[BTreeMap<String, NoteInfo>],
) -> Result<(), Error> {
	for (scope, note_map) in scope_list.iter().zip(note_map_list) {
		if let Some((raw, item)) = edited_pair(scope, note_map) {
			return Err(Error::EditedNoteId {
				dir: scope.context.name.dir.to_owned(),
				id: raw.clone(),
				item: item.clone(),
			});
		}
	}
	Ok(())
}

fn edited_pair<'scope>(
	scope: &'scope Scope<'_>,
	note_map: &'scope BTreeMap<String, NoteInfo>,
) -> Option<(&'scope String, &'scope String)> {
	scope
		.previous
		.note
		.keys()
		.filter(|recorded| !note_map.contains_key(*recorded))
		.find_map(|recorded| {
			note_map
				.keys()
				.filter(|raw| is_unknown(scope, raw))
				.find(|raw| normalised(raw) == *recorded)
				.map(|raw| (raw, recorded))
		})
}

fn is_unknown(scope: &Scope<'_>, raw: &str) -> bool {
	!scope.loaded_list.iter().any(|loaded| loaded.view.id == raw)
}

fn normalised(raw: &str) -> String {
	text_from_html(raw).trim().to_lowercase()
}
