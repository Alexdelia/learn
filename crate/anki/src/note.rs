extern crate alloc;

use alloc::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewNote {
	pub deck: String,
	pub field: BTreeMap<String, String>,
	pub model: String,
	pub tag_list: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NoteInfo {
	pub card_list: Vec<u64>,
	pub field: BTreeMap<String, String>,
	pub model_name: String,
	pub modified: i64,
	pub note_id: u64,
	pub tag_list: Vec<String>,
}
