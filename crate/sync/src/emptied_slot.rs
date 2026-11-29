extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use item::SLOT_LIST;

pub(crate) fn emptied_slot_list(note: &NoteInfo, repo: &BTreeMap<String, String>) -> Vec<u8> {
	SLOT_LIST
		.into_iter()
		.filter(|slot| {
			let key = format!("picture_{slot}");
			is_filled(note.field.get(&key)) && !is_filled(repo.get(&key))
		})
		.collect()
}

fn is_filled(value: Option<&String>) -> bool {
	value.is_some_and(|text| !text.is_empty())
}
