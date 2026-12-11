extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs;

use item::parse_item;
use store::Store;
use subject::{AdoptedMedia, Adoption, Error, FileWrite};

use crate::adopt::adopt;

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	iron\telement\tIron\tFe\t26\tIron\n";

fn repo(index: &str) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	fs::write(directory.path().join("index.tsv"), index).unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn zinc_field() -> BTreeMap<String, String> {
	[
		("id", "zinc"),
		("kind", "element"),
		("name", "Zinc"),
		("symbol", "Zn"),
		("number", "30"),
		("hook", "Galvanised steel"),
		("picture_1", "<img src=\"phone.JPEG\">"),
		("picture_kind_1", "use"),
		("caption_1", "Roof"),
	]
	.into_iter()
	.map(|(key, value)| (key.to_owned(), value.to_owned()))
	.collect()
}

fn adopted(field: &BTreeMap<String, String>, index: &str) -> Adoption {
	let (_directory, store) = repo(index);
	adopt(&store, field).unwrap().unwrap()
}

fn reason(field: &BTreeMap<String, String>) -> String {
	let (_directory, store) = repo(INDEX);
	adopt(&store, field).unwrap().unwrap_err()
}

#[test]
fn adoption_carries_item_text_index_and_media() {
	let adoption = adopted(&zinc_field(), INDEX);

	assert_eq!(adoption.id, "zinc");
	assert_eq!(
		adoption.hint,
		"add sources in item.toml and the wikipedia title in index.tsv, fill every empty picture field (caption, license, source, author) or replace with learn image, and run learn rank"
	);
	assert_eq!(
		adoption.index_write,
		Some(FileWrite {
			path: "index.tsv".to_owned(),
			text: format!("{INDEX}zinc\telement\tZinc\tZn\t30\t\n"),
		})
	);
	assert_eq!(
		adoption.media_list,
		[AdoptedMedia {
			anki_name: "phone.JPEG".to_owned(),
			label: "picture 1".to_owned(),
			path: "zinc/picture-1.jpg".to_owned(),
		}]
	);
	let item = parse_item(&adoption.text).unwrap();
	assert_eq!(item.name, "Zinc");
	assert_eq!(item.picture_list[0].file, "picture-1.jpg");
}

#[test]
fn adoption_skips_index_row_when_present() {
	let index = format!("{INDEX}zinc\telement\tZinc\tZn\t30\tZinc\n");

	assert_eq!(adopted(&zinc_field(), &index).index_write, None);
}

#[test]
fn note_without_picture_has_no_media() {
	let mut field = zinc_field();
	let _removed = field.remove("picture_1");

	assert_eq!(adopted(&field, INDEX).media_list, []);
}

#[test]
fn bad_field_is_a_reason() {
	let mut field = zinc_field();
	let _replaced = field.insert("kind".to_owned(), "rock".to_owned());

	assert_eq!(reason(&field), "kind: unknown kind rock");
}

#[test]
fn tab_in_index_cell_is_a_reason() {
	let mut field = zinc_field();
	let _replaced = field.insert("name".to_owned(), "Zi\tnc".to_owned());

	assert!(reason(&field).starts_with("index.tsv: "));
}

#[test]
fn unreadable_index_is_an_error() {
	let (_directory, store) = repo("bad\n");

	assert_eq!(
		adopt(&store, &zinc_field()),
		Err(Error::Parse {
			file: "index.tsv".to_owned(),
			message: "wrong header: bad".to_owned(),
		})
	);
}

#[test]
fn unreadable_repo_root_is_an_error() {
	let (directory, _store) = repo(INDEX);
	let store = Store::new(directory.path().join("absent"));

	assert!(matches!(adopt(&store, &zinc_field()), Err(Error::Store(_))));
}

#[test]
fn index_that_is_not_a_file_is_an_error() {
	let (directory, store) = repo(INDEX);
	fs::remove_file(directory.path().join("index.tsv")).unwrap();
	fs::create_dir_all(directory.path().join("index.tsv")).unwrap();

	assert!(matches!(adopt(&store, &zinc_field()), Err(Error::Store(_))));
}
