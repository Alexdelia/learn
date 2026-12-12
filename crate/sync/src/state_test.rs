extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs;

use anki::Flag;
use store::Store;

use crate::error::Error;
use crate::state::{Seen, State, load_state, parse_state, render_state, save_state};

fn state() -> State {
	State {
		note: [
			(
				"gold".to_owned(),
				Seen {
					flag: [
						("outline_name".to_owned(), Flag::Red),
						("map_name".to_owned(), Flag::Red),
					]
					.into(),
					mastered: true,
					modified: 1_764_300_001,
				},
			),
			(
				"germanium".to_owned(),
				Seen {
					flag: BTreeMap::new(),
					mastered: false,
					modified: 1_764_300_000,
				},
			),
		]
		.into(),
	}
}

fn bad(text: &str) -> String {
	parse_state(text).unwrap_err().to_string()
}

#[test]
fn render_then_parse_round_trips() {
	let text = render_state(&state()).unwrap();

	assert_eq!(
		text,
		"id\tmodified\tmastered\tflag\ngermanium\t1764300000\tfalse\t\ngold\t1764300001\ttrue\tmap_name:red,outline_name:red\n"
	);
	assert_eq!(parse_state(&text).unwrap(), state());
}

#[test]
fn absent_file_is_empty_state() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(load_state(&store).unwrap(), State::default());
}

#[test]
fn save_then_load_round_trips() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	save_state(&store, &state()).unwrap();

	assert_eq!(load_state(&store).unwrap(), state());
}

#[test]
fn wrong_header_names_the_file() {
	assert_eq!(bad("id\tseen\n"), "sync.tsv: wrong header: id\tseen");
}

#[test]
fn bad_modified_names_the_line() {
	assert_eq!(
		bad("id\tmodified\tmastered\ngold\tsoon\tfalse\n"),
		"sync.tsv: line 2: modified: invalid digit found in string"
	);
}

#[test]
fn bad_mastered_names_the_line() {
	assert_eq!(
		bad("id\tmodified\tmastered\ngold\t1\tmaybe\n"),
		"sync.tsv: line 2: mastered: provided string was not `true` or `false`"
	);
}

#[test]
fn unreadable_state_is_a_store_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("sync.tsv")).unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert!(matches!(load_state(&store), Err(Error::Store(_))));
}

#[test]
fn tab_in_id_is_refused_on_save() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let state = State {
		note: [(
			"a\tb".to_owned(),
			Seen {
				flag: BTreeMap::new(),
				mastered: false,
				modified: 1,
			},
		)]
		.into(),
	};

	assert!(save_state(&store, &state).is_err());
}

#[test]
fn tab_in_id_is_refused() {
	let state = State {
		note: [(
			"a\tb".to_owned(),
			Seen {
				flag: BTreeMap::new(),
				mastered: false,
				modified: 1,
			},
		)]
		.into(),
	};

	assert!(
		matches!(render_state(&state), Err(error) if error.to_string().starts_with("sync.tsv:"))
	);
}

#[test]
fn old_header_reads_without_flag() {
	let old = "id\tmodified\tmastered\ngermanium\t1764300000\tfalse\ngold\t1764300001\ttrue\n";

	let parsed = parse_state(old).unwrap();

	assert!(parsed.note.values().all(|seen| seen.flag.is_empty()));
	assert_eq!(
		render_state(&parsed).unwrap(),
		"id\tmodified\tmastered\tflag\ngermanium\t1764300000\tfalse\t\ngold\t1764300001\ttrue\t\n"
	);
}

#[test]
fn old_header_with_bad_row_names_the_row_not_the_header() {
	assert_eq!(
		bad("id\tmodified\tmastered\ngold\t1\n"),
		"sync.tsv: line 2: 2 cells, expected 3"
	);
}

#[test]
fn bad_flag_color_names_the_line() {
	assert_eq!(
		bad("id\tmodified\tmastered\tflag\ngold\t1\ttrue\tmap_name:mauve\n"),
		"sync.tsv: line 2: flag: unknown color `mauve`"
	);
}

#[test]
fn flag_pair_without_colon_names_the_line() {
	assert_eq!(
		bad("id\tmodified\tmastered\tflag\ngold\t1\ttrue\tmap_name\n"),
		"sync.tsv: line 2: flag: pair without `:`: map_name"
	);
}

#[test]
fn unknown_card_name_is_kept() {
	let parsed =
		parse_state("id\tmodified\tmastered\tflag\ngold\t1\ttrue\tno_such_card:blue\n").unwrap();

	assert_eq!(
		parsed.note["gold"].flag,
		BTreeMap::from([("no_such_card".to_owned(), Flag::Blue)])
	);
}
