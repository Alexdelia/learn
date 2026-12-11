extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;

use crate::load::Loaded;
use crate::tag::{TODO, has_tag};

pub(crate) fn is_held(loaded: &Loaded, note_map: &BTreeMap<String, NoteInfo>) -> bool {
	has_tag(&loaded.view.tag_list, TODO) && !note_map.contains_key(&loaded.view.id)
}
