extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use store::Store;
use test_support::{FakeCollection, FakeSubject};

use crate::error::Error;
use crate::every_note_guard::ensure_some_note_left;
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

#[test]
fn subject_without_row_passes_with_no_note() {
	let (_directory, store) = store();
	let collection = FakeCollection::new();
	let subject = FakeSubject::alpha();
	let scope_list = [scope(&collection, &subject, &store, &[])];

	assert_eq!(
		ensure_some_note_left(&scope_list, &[BTreeMap::new()]),
		Ok(())
	);
}

#[test]
fn subject_with_one_recorded_note_left_passes() {
	let (_directory, store) = store();
	let collection = FakeCollection::new();
	let subject = FakeSubject::alpha();
	let scope_list = [scope(&collection, &subject, &store, &["one", "two"])];

	assert_eq!(
		ensure_some_note_left(&scope_list, &[note_map(&["two", "other"])]),
		Ok(())
	);
}

#[test]
fn subject_with_every_recorded_note_missing_fails_naming_its_dir() {
	let (_directory, store) = store();
	let collection = FakeCollection::new();
	let subject = FakeSubject::alpha();
	let scope_list = [scope(&collection, &subject, &store, &["one", "two"])];

	assert_eq!(
		ensure_some_note_left(&scope_list, &[note_map(&["other"])]),
		Err(Error::EveryNoteMissing("alpha".to_owned()))
	);
	assert_eq!(
		ensure_some_note_left(&scope_list, &[BTreeMap::new()]),
		Err(Error::EveryNoteMissing("alpha".to_owned()))
	);
}

#[test]
fn only_the_subject_with_every_note_missing_is_named() {
	let (_alpha_directory, alpha_store) = store();
	let (_beta_directory, beta_store) = store();
	let collection = FakeCollection::new();
	let alpha = FakeSubject::alpha();
	let beta = FakeSubject::beta();
	let scope_list = [
		scope(&collection, &alpha, &alpha_store, &["one"]),
		scope(&collection, &beta, &beta_store, &["two"]),
	];

	assert_eq!(
		ensure_some_note_left(&scope_list, &[note_map(&["one"]), BTreeMap::new()]),
		Err(Error::EveryNoteMissing("beta".to_owned()))
	);
}
