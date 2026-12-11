extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use anki::NoteInfo;
use store::Store;
use subject::{CardOrder, Error, Subject as _};

use crate::subject::FakeSubject;

fn store_with(id_list: &[&str]) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	for id in id_list {
		fs::create_dir_all(directory.path().join(id)).unwrap();
		fs::write(directory.path().join(id).join("item.toml"), "").unwrap();
	}
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn note() -> NoteInfo {
	NoteInfo {
		card_list: Vec::new(),
		field: BTreeMap::new(),
		model_name: String::new(),
		modified: 0,
		note_id: 1,
		tag_list: Vec::new(),
	}
}

#[test]
fn id_separator_is_dash() {
	assert_eq!(FakeSubject::alpha().id_separator(), '-');
}

#[test]
fn alpha_and_beta_have_distinct_names() {
	let alpha = FakeSubject::alpha().name();
	let beta = FakeSubject::beta().name();

	assert_eq!(
		(alpha.deck, alpha.dir, alpha.model),
		("learn::alpha", "alpha", "learn-alpha")
	);
	assert_eq!(
		(beta.deck, beta.dir, beta.model),
		("learn::beta", "beta", "learn-beta")
	);
}

#[test]
fn load_gives_one_view_per_item_directory() {
	let (_directory, store) = store_with(&["one", "two"]);

	let view_list = FakeSubject::alpha().load(&store).unwrap();

	let id_list: Vec<&str> = view_list.iter().map(|view| view.id.as_str()).collect();
	assert_eq!(id_list, ["one", "two"]);
	assert_eq!(view_list[0].field["id"], "one");
	assert_eq!(view_list[0].text, "id = \"one\"\n");
}

#[test]
fn model_is_named_after_the_subject_and_has_the_card_list() {
	let store = Store::new(PathBuf::new());
	let subject = FakeSubject::beta();

	let model = subject.model(&store).unwrap();

	assert_eq!(model.name, "learn-beta");
	assert_eq!(model.field_list, ["id"]);
	let template_name: Vec<&str> = model
		.template_list
		.iter()
		.map(|template| template.name.as_str())
		.collect();
	assert_eq!(template_name, subject.card_list());
}

#[test]
fn order_defaults_to_an_empty_by_note_and_can_be_replaced() {
	let store = Store::new(PathBuf::new());

	assert_eq!(
		FakeSubject::alpha().order(&store, &[]),
		Ok(CardOrder::ByNote(BTreeMap::new()))
	);
	assert_eq!(
		FakeSubject::alpha()
			.with_order(Err(Error::Load("down".to_owned())))
			.order(&store, &[]),
		Err(Error::Load("down".to_owned()))
	);
}

#[test]
fn adopt_refuses_pull_keeps_text_and_text_field_list_is_empty() {
	let store = Store::new(PathBuf::new());
	let subject = FakeSubject::alpha();

	assert_eq!(
		subject.adopt(&store, &BTreeMap::new()),
		Ok(Err("fake".to_owned()))
	);
	assert_eq!(subject.pull("text", &note()), Ok("text".to_owned()));
	assert_eq!(subject.text_field_list(), Vec::<String>::new());
}

#[test]
fn load_fails_when_the_root_is_unreadable() {
	let directory = tempfile::tempdir().unwrap();
	let root = directory.path().join("file");
	fs::write(&root, "").unwrap();

	let result = FakeSubject::alpha().load(&Store::new(root));

	assert!(matches!(result, Err(Error::Store(_))));
}

#[test]
fn remove_deletes_the_item_folder_only() {
	let (directory, store) = store_with(&["iron", "zinc"]);

	FakeSubject::alpha().remove(&store, "iron").unwrap();

	assert!(!directory.path().join("iron").exists());
	assert!(directory.path().join("zinc/item.toml").exists());
}

#[test]
fn remove_of_unknown_item_is_error() {
	let (_directory, store) = store_with(&[]);

	assert_eq!(
		FakeSubject::alpha().remove(&store, "iron"),
		Err(Error::Store(store::Error::NoItem("iron".to_owned())))
	);
}

#[test]
fn order_records_the_view_ids_it_was_given() {
	let (_directory, store) = store_with(&["iron", "zinc"]);
	let subject = FakeSubject::alpha();
	let view_list = subject.load(&store).unwrap();

	let _order = subject.order(&store, &view_list).unwrap();
	let _again = subject.order(&store, &view_list[..1]).unwrap();

	assert_eq!(
		subject.order_view_id_list(),
		[
			vec!["iron".to_owned(), "zinc".to_owned()],
			vec!["iron".to_owned()]
		]
	);
}
