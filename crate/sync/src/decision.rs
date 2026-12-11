extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use html_text::field_text;

use crate::state::Seen;
use crate::tag::{has_tag, is_item_tag};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Decision<'note> {
	Create,
	Delete,
	Pull(&'note NoteInfo),
	Push(&'note NoteInfo),
	Same(&'note NoteInfo),
}

pub(crate) fn decide<'note>(
	repo: &BTreeMap<String, String>,
	note: Option<&'note NoteInfo>,
	seen: Option<&Seen>,
	item_tag_list: &[String],
	text_field_list: &[String],
) -> Decision<'note> {
	let Some(found) = note else {
		return if seen.is_some() {
			Decision::Delete
		} else {
			Decision::Create
		};
	};
	if seen.is_none_or(|record| record.modified != found.modified) {
		Decision::Pull(found)
	} else if repo
		.iter()
		.any(|(key, value)| differs(key, value, found, text_field_list))
		|| item_tag_list
			.iter()
			.filter(|tag| is_item_tag(tag))
			.any(|tag| !has_tag(&found.tag_list, tag))
	{
		Decision::Push(found)
	} else {
		Decision::Same(found)
	}
}

fn differs(key: &str, repo_value: &str, note: &NoteInfo, text_field_list: &[String]) -> bool {
	let note_value = note.field.get(key).map_or("", String::as_str);
	if text_field_list.iter().any(|field| field == key) {
		field_text(repo_value) != field_text(note_value)
	} else {
		repo_value != note_value
	}
}
