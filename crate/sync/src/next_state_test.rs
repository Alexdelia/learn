extern crate alloc;

use alloc::collections::BTreeMap;

use anki::Flag;
use subject::ItemView;

use crate::item_outcome::ItemOutcome;
use crate::load::Loaded;
use crate::next_state::next_state;
use crate::repo_progress::RepoProgress;
use crate::state::{Seen, State};

fn loaded(id: &str) -> Loaded {
	Loaded {
		progress: RepoProgress {
			mastered: None,
			text: None,
		},
		view: ItemView {
			field: BTreeMap::new(),
			id: id.to_owned(),
			media_list: Vec::new(),
			tag_list: Vec::new(),
			text: String::new(),
		},
	}
}

fn previous() -> State {
	State {
		note: BTreeMap::from([(
			"gold".to_owned(),
			Seen {
				flag: BTreeMap::from([("map_name".to_owned(), Flag::Red)]),
				mastered: false,
				modified: 1,
			},
		)]),
	}
}

#[test]
fn recorded_note_keeps_previous_flag() {
	let applied = BTreeMap::from([("gold".to_owned(), ItemOutcome::Recorded(5))]);

	let next = next_state(&[loaded("gold")], &applied, &BTreeMap::new(), &previous());

	assert_eq!(next.note["gold"].modified, 5);
	assert_eq!(
		next.note["gold"].flag,
		BTreeMap::from([("map_name".to_owned(), Flag::Red)])
	);
}

#[test]
fn recorded_note_without_previous_has_no_flag() {
	let applied = BTreeMap::from([("gold".to_owned(), ItemOutcome::Recorded(5))]);

	let next = next_state(
		&[loaded("gold")],
		&applied,
		&BTreeMap::new(),
		&State::default(),
	);

	assert!(next.note["gold"].flag.is_empty());
}
