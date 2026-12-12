extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use subject::ItemView;

use crate::held::is_held;
use crate::load::Loaded;
use crate::repo_progress::RepoProgress;
use crate::state::Seen;

const SEEN: Seen = Seen {
	flag: BTreeMap::new(),
	mastered: false,
	modified: 1,
};

fn loaded(id: &str, tag_list: &[&str]) -> Loaded {
	Loaded {
		progress: RepoProgress {
			flag: BTreeMap::new(),
			mastered: None,
			text: None,
		},
		view: ItemView {
			field: BTreeMap::new(),
			id: id.to_owned(),
			media_list: Vec::new(),
			tag_list: tag_list.iter().map(|tag| (*tag).to_owned()).collect(),
			text: String::new(),
		},
	}
}

fn note_map(id: &str) -> BTreeMap<String, NoteInfo> {
	BTreeMap::from([(
		id.to_owned(),
		NoteInfo {
			card_list: Vec::new(),
			field: BTreeMap::new(),
			model_name: "learn-chemistry".to_owned(),
			modified: 1,
			note_id: 1,
			tag_list: Vec::new(),
		},
	)])
}

#[test]
fn todo_item_without_note_is_held() {
	assert!(is_held(
		&loaded("iron", &["metal", "todo"]),
		&BTreeMap::new(),
		None
	));
}

#[test]
fn todo_item_with_note_is_not_held() {
	assert!(!is_held(
		&loaded("iron", &["todo"]),
		&note_map("iron"),
		None
	));
}

#[test]
fn item_without_todo_is_not_held() {
	assert!(!is_held(
		&loaded("iron", &["metal"]),
		&BTreeMap::new(),
		None
	));
}

#[test]
fn todo_in_other_case_is_held() {
	assert!(is_held(&loaded("iron", &["ToDo"]), &BTreeMap::new(), None));
}

#[test]
fn todo_item_with_row_and_no_note_is_not_held() {
	assert!(!is_held(
		&loaded("iron", &["todo"]),
		&BTreeMap::new(),
		Some(&SEEN)
	));
}
