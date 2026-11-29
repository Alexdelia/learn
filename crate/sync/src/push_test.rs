use std::fs;

use anki::Collection as _;
use item::{Item, Store, parse_item};
use test_support::FakeCollection;

use crate::error::Error;
use crate::push::push_media;

const MEDIA: &str = "learn-chemistry-iron.jpg";

fn item() -> Item {
	parse_item(
		"hook = \"h\"\nid = \"iron\"\nkind = \"element\"\nname = \"Iron\"\n\n[image]\nfile = \"image.jpg\"\n",
	)
	.unwrap()
}

fn store_with_image() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("iron")).unwrap();
	fs::write(directory.path().join("iron/image.jpg"), b"new").unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn stores_missing_media() {
	let (_directory, store) = store_with_image();
	let collection = FakeCollection::new();

	push_media(&collection, &store, &item()).unwrap();

	assert_eq!(
		collection.retrieve_media_file(MEDIA).unwrap(),
		Some(b"new".to_vec())
	);
}

#[test]
fn skips_identical_media() {
	let (_directory, store) = store_with_image();
	let collection = FakeCollection::new();
	collection.store_media_file(MEDIA, b"new").unwrap();
	collection.fail_call("store_media_file", 0);

	assert_eq!(push_media(&collection, &store, &item()), Ok(()));
}

#[test]
fn replaces_different_media() {
	let (_directory, store) = store_with_image();
	let collection = FakeCollection::new();
	collection.store_media_file(MEDIA, b"old").unwrap();

	push_media(&collection, &store, &item()).unwrap();

	assert_eq!(
		collection.retrieve_media_file(MEDIA).unwrap(),
		Some(b"new".to_vec())
	);
}

#[test]
fn missing_image_file_fails() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(
		push_media(&FakeCollection::new(), &store, &item()),
		Err(Error::MissingFile("iron/image.jpg".to_owned()))
	);
}

#[test]
fn unreachable_anki_fails() {
	let (_directory, store) = store_with_image();
	let collection = FakeCollection::new();
	collection.set_unreachable();

	assert!(matches!(
		push_media(&collection, &store, &item()),
		Err(Error::Anki(_))
	));
}

#[test]
fn unreadable_image_is_store_error() {
	let (directory, store) = store_with_image();
	fs::remove_file(directory.path().join("iron/image.jpg")).unwrap();
	fs::create_dir_all(directory.path().join("iron/image.jpg")).unwrap();

	assert!(matches!(
		push_media(&FakeCollection::new(), &store, &item()),
		Err(Error::Store(_))
	));
}

#[test]
fn failed_store_is_anki_error() {
	let (_directory, store) = store_with_image();
	let collection = FakeCollection::new();
	collection.fail_call("store_media_file", 0);

	assert!(matches!(
		push_media(&collection, &store, &item()),
		Err(Error::Anki(_))
	));
}
