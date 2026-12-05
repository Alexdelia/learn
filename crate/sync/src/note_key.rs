use anki::NoteInfo;

pub(crate) fn note_key(note: &NoteInfo) -> String {
	note.field
		.get("id")
		.filter(|id| !id.is_empty())
		.cloned()
		.unwrap_or_else(|| format!("note {}", note.note_id))
}
