use std::fs;

use anki::Collection as _;
use store::Store;
use test_support::FakeCollection;

use crate::error::Error;
use crate::repo_media::push_repo_media;

fn repo_with(file_list: &[(&str, &[u8])]) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	for &(path, bytes) in file_list {
		let full = directory.path().join(path);
		fs::create_dir_all(full.parent().unwrap()).unwrap();
		fs::write(full, bytes).unwrap();
	}
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn pushes_every_media_file_under_its_own_name() {
	let (_directory, store) = repo_with(&[
		("anki/media/_learn-judge.wasm", b"wasm"),
		("anki/media/_learn-extra.css", b"css"),
	]);
	let collection = FakeCollection::new();

	push_repo_media(&collection, &store).unwrap();

	assert_eq!(
		collection.retrieve_media_file("_learn-judge.wasm").unwrap(),
		Some(b"wasm".to_vec())
	);
	assert_eq!(
		collection.retrieve_media_file("_learn-extra.css").unwrap(),
		Some(b"css".to_vec())
	);
}

#[test]
fn replaces_different_bytes() {
	let (_directory, store) = repo_with(&[("anki/media/_learn-judge.wasm", b"new")]);
	let collection = FakeCollection::new();
	collection
		.store_media_file("_learn-judge.wasm", b"old")
		.unwrap();

	push_repo_media(&collection, &store).unwrap();

	assert_eq!(
		collection.retrieve_media_file("_learn-judge.wasm").unwrap(),
		Some(b"new".to_vec())
	);
}

#[test]
fn skips_identical_bytes() {
	let (_directory, store) = repo_with(&[("anki/media/_learn-judge.wasm", b"wasm")]);
	let collection = FakeCollection::new();
	collection
		.store_media_file("_learn-judge.wasm", b"wasm")
		.unwrap();
	collection.fail_call("store_media_file", 0);

	assert_eq!(push_repo_media(&collection, &store), Ok(()));
}

#[test]
fn missing_media_folder_pushes_nothing() {
	let (_directory, store) = repo_with(&[]);
	let collection = FakeCollection::new();
	collection.set_bridge_down();

	assert_eq!(push_repo_media(&collection, &store), Ok(()));
}

#[test]
fn nested_file_is_not_media() {
	let (_directory, store) = repo_with(&[("anki/media/sub/deep.png", b"deep")]);
	let collection = FakeCollection::new();
	collection.set_bridge_down();

	assert_eq!(push_repo_media(&collection, &store), Ok(()));
}

#[test]
fn store_failure_is_reported() {
	let (_directory, store) = repo_with(&[("anki/media/_learn-judge.wasm", b"wasm")]);
	let collection = FakeCollection::new();
	collection.fail_call("store_media_file", 0);

	assert!(push_repo_media(&collection, &store).is_err());
}

#[test]
fn unreadable_media_folder_is_reported() {
	let (_directory, store) = repo_with(&[("anki/media", b"not a folder")]);
	let collection = FakeCollection::new();

	assert!(matches!(
		push_repo_media(&collection, &store),
		Err(Error::Store(_))
	));
}
