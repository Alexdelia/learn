extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use store::Store;
use test_support::{FakeCollection, FakeSubject};

use crate::edited_note_id_guard::ensure_no_edited_note_id;
use crate::error::Error;
use crate::state::{Seen, State};
use crate::subject_scope::{Scope, load_scope};

const SEEN: Seen = Seen {
	flag: BTreeMap::new(),
	mastered: false,
	modified: 1,
};

fn scope<'scope>(
	collection: &'scope FakeCollection,
	subject: &'scope FakeSubject,
	store: &'scope Store,
	id_list: &[&str],
) -> Scope<'scope> {
	let mut loaded = load_scope(collection, subject, store).unwrap();
	loaded.previous = State {
		note: id_list.iter().map(|id| ((*id).to_owned(), SEEN)).collect(),
	};
	loaded
}

fn note_map(id_list: &[&str]) -> BTreeMap<String, NoteInfo> {
	id_list
		.iter()
		.map(|id| {
			(
				(*id).to_owned(),
				NoteInfo {
					card_list: Vec::new(),
					field: BTreeMap::new(),
					model_name: "learn-alpha".to_owned(),
					modified: 1,
					note_id: 1,
					tag_list: Vec::new(),
				},
			)
		})
		.collect()
}

fn store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn edited(recorded: &[&str], note: &[&str]) -> Result<(), Error> {
	let (_directory, store) = store();
	let collection = FakeCollection::new();
	let subject = FakeSubject::alpha();
	let scope_list = [scope(&collection, &subject, &store, recorded)];

	ensure_no_edited_note_id(&scope_list, &[note_map(note)])
}

fn edited_error(id: &str, item: &str) -> Error {
	Error::EditedNoteId {
		dir: "alpha".to_owned(),
		id: id.to_owned(),
		item: item.to_owned(),
	}
}

#[test]
fn capitalised_id_is_refused() {
	assert_eq!(
		edited(&["zinc"], &["Zinc"]),
		Err(edited_error("Zinc", "zinc"))
	);
}

#[test]
fn id_with_line_break_is_refused() {
	assert_eq!(
		edited(&["zinc"], &["zinc<br>"]),
		Err(edited_error("zinc<br>", "zinc"))
	);
}

#[test]
fn id_with_trailing_space_is_refused() {
	assert_eq!(
		edited(&["zinc"], &["zinc "]),
		Err(edited_error("zinc ", "zinc"))
	);
}

#[test]
fn id_with_non_breaking_space_is_refused() {
	assert_eq!(
		edited(&["zinc"], &["zinc&nbsp;"]),
		Err(edited_error("zinc&nbsp;", "zinc"))
	);
}

#[test]
fn unrelated_unknown_note_passes() {
	assert_eq!(edited(&["zinc"], &["copper"]), Ok(()));
}

#[test]
fn exact_note_passes_beside_an_unknown_look_alike() {
	assert_eq!(edited(&["zinc"], &["zinc", "Zinc"]), Ok(()));
}

#[test]
fn subject_without_row_passes() {
	assert_eq!(edited(&[], &["Zinc"]), Ok(()));
}

#[test]
fn second_subject_is_named() {
	let (_alpha_directory, alpha_store) = store();
	let (_beta_directory, beta_store) = store();
	let collection = FakeCollection::new();
	let alpha = FakeSubject::alpha();
	let beta = FakeSubject::beta();
	let scope_list = [
		scope(&collection, &alpha, &alpha_store, &["one"]),
		scope(&collection, &beta, &beta_store, &["zinc"]),
	];

	assert_eq!(
		ensure_no_edited_note_id(&scope_list, &[note_map(&["one"]), note_map(&["Zinc"])]),
		Err(Error::EditedNoteId {
			dir: "beta".to_owned(),
			id: "Zinc".to_owned(),
			item: "zinc".to_owned(),
		})
	);
}
