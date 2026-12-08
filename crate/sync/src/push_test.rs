use std::fs;

use anki::Collection as _;
use chemistry::Chemistry;
use item::{Item, parse_item};
use store::Store;
use subject::Subject as _;
use test_support::FakeCollection;

use crate::error::Error;
use crate::push::push_media;

const MEDIA: &str = "learn-chemistry-iron-1.jpg";

const THIRD_MEDIA: &str = "learn-chemistry-iron-3.jpg";

const HEAD: &str = "hook = \"h\"\nid = \"iron\"\nkind = \"element\"\nname = \"Iron\"\n";

const FIRST: &str = "\n[[picture]]\nfile = \"picture-1.jpg\"\nkind = \"nature\"\nslot = 1\n";

const THIRD: &str = "\n[[picture]]\nfile = \"picture-3.jpg\"\nkind = \"use\"\nslot = 3\n";

fn item() -> Item {
	parse_item(&format!("{HEAD}{FIRST}")).unwrap()
}

fn store_with_picture() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("iron")).unwrap();
	fs::write(directory.path().join("iron/picture-1.jpg"), b"new").unwrap();
	fs::write(directory.path().join("iron/picture-3.jpg"), b"third").unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn pushes_media_per_picture() {
	let (_directory, store) = store_with_picture();
	let collection = FakeCollection::new();
	let item = parse_item(&format!("{HEAD}{FIRST}{THIRD}")).unwrap();

	push_media(&collection, &store, &item, Chemistry.name().model).unwrap();

	assert_eq!(
		collection.retrieve_media_file(MEDIA).unwrap(),
		Some(b"new".to_vec())
	);
	assert_eq!(
		collection.retrieve_media_file(THIRD_MEDIA).unwrap(),
		Some(b"third".to_vec())
	);
}

#[test]
fn unchanged_media_not_pushed() {
	let (_directory, store) = store_with_picture();
	let collection = FakeCollection::new();
	let item = parse_item(&format!("{HEAD}{FIRST}{THIRD}")).unwrap();
	collection.store_media_file(MEDIA, b"new").unwrap();
	collection.store_media_file(THIRD_MEDIA, b"third").unwrap();
	collection.fail_call("store_media_file", 0);

	assert_eq!(
		push_media(&collection, &store, &item, Chemistry.name().model),
		Ok(())
	);
}

#[test]
fn item_without_picture_pushes_nothing() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let collection = FakeCollection::new();
	collection.set_bridge_down();

	assert_eq!(
		push_media(
			&collection,
			&store,
			&parse_item(HEAD).unwrap(),
			Chemistry.name().model,
		),
		Ok(())
	);
}

#[test]
fn stores_missing_media() {
	let (_directory, store) = store_with_picture();
	let collection = FakeCollection::new();

	push_media(&collection, &store, &item(), Chemistry.name().model).unwrap();

	assert_eq!(
		collection.retrieve_media_file(MEDIA).unwrap(),
		Some(b"new".to_vec())
	);
}

#[test]
fn skips_identical_media() {
	let (_directory, store) = store_with_picture();
	let collection = FakeCollection::new();
	collection.store_media_file(MEDIA, b"new").unwrap();
	collection.fail_call("store_media_file", 0);

	assert_eq!(
		push_media(&collection, &store, &item(), Chemistry.name().model),
		Ok(())
	);
}

#[test]
fn replaces_different_media() {
	let (_directory, store) = store_with_picture();
	let collection = FakeCollection::new();
	collection.store_media_file(MEDIA, b"old").unwrap();

	push_media(&collection, &store, &item(), Chemistry.name().model).unwrap();

	assert_eq!(
		collection.retrieve_media_file(MEDIA).unwrap(),
		Some(b"new".to_vec())
	);
}

#[test]
fn missing_picture_file_fails() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(
		push_media(
			&FakeCollection::new(),
			&store,
			&item(),
			Chemistry.name().model
		),
		Err(Error::MissingFile("iron/picture-1.jpg".to_owned()))
	);
}

#[test]
fn bridge_down_fails() {
	let (_directory, store) = store_with_picture();
	let collection = FakeCollection::new();
	collection.set_bridge_down();

	assert!(matches!(
		push_media(&collection, &store, &item(), Chemistry.name().model),
		Err(Error::Anki(_))
	));
}

#[test]
fn unreadable_picture_is_store_error() {
	let (directory, store) = store_with_picture();
	fs::remove_file(directory.path().join("iron/picture-1.jpg")).unwrap();
	fs::create_dir_all(directory.path().join("iron/picture-1.jpg")).unwrap();

	assert!(matches!(
		push_media(
			&FakeCollection::new(),
			&store,
			&item(),
			Chemistry.name().model
		),
		Err(Error::Store(_))
	));
}

#[test]
fn failed_store_is_anki_error() {
	let (_directory, store) = store_with_picture();
	let collection = FakeCollection::new();
	collection.fail_call("store_media_file", 0);

	assert!(matches!(
		push_media(&collection, &store, &item(), Chemistry.name().model),
		Err(Error::Anki(_))
	));
}
