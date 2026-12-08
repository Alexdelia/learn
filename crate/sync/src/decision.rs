extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;

use crate::field_text::field_text;
use crate::state::Seen;
use crate::tag::{has_tag, is_item_tag};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Decision {
	Create { recreated: bool },
	Pull,
	Push,
	Same,
}

pub(crate) fn decide(
	repo: &BTreeMap<String, String>,
	note: Option<&NoteInfo>,
	seen: Option<&Seen>,
	item_tag_list: &[String],
	text_field_list: &[String],
) -> Decision {
	let Some(found) = note else {
		return Decision::Create {
			recreated: seen.is_some(),
		};
	};
	if seen.is_none_or(|record| record.modified != found.modified) {
		Decision::Pull
	} else if repo
		.iter()
		.any(|(key, value)| differs(key, value, found, text_field_list))
		|| item_tag_list
			.iter()
			.filter(|tag| is_item_tag(tag))
			.any(|tag| !has_tag(&found.tag_list, tag))
	{
		Decision::Push
	} else {
		Decision::Same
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
