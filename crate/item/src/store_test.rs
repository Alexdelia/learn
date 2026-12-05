use core::fmt::Debug;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use crate::error::Error;
use crate::kind::Kind;
use crate::root_entry::{RootEntry, RootEntryKind};
use crate::store::Store;

fn assert_io_error<T>(result: Result<T, Error>, path: &Path)
where
	T: Debug,
{
	let error = result.unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with(&format!("{}: ", path.display()))
	);
}

fn store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn index_reads_index_file() {
	let (directory, store) = store();
	fs::write(
		directory.path().join("index.tsv"),
		"id\tkind\tname\tsymbol\tnumber\twikipedia\nx\talloy\tX\t\t\tX\n",
	)
	.unwrap();

	let entry_list = store.index().unwrap();

	assert_eq!(entry_list.len(), 1);
	assert_eq!(entry_list[0].kind, Kind::Alloy);
}

#[test]
fn index_absent_is_error() {
	let (directory, store) = store();

	assert_io_error(store.index(), &directory.path().join("index.tsv"));
}

#[test]
fn item_id_list_skips_dirs_without_item_file() {
	let (directory, store) = store();
	fs::create_dir_all(directory.path().join("zinc")).unwrap();
	fs::write(directory.path().join("zinc/item.toml"), "").unwrap();
	fs::create_dir_all(directory.path().join("iron")).unwrap();
	fs::write(directory.path().join("iron/item.toml"), "").unwrap();
	fs::create_dir_all(directory.path().join("card")).unwrap();
	fs::write(directory.path().join("card/style.css"), "").unwrap();
	fs::write(directory.path().join("index.tsv"), "").unwrap();

	assert_eq!(store.item_id_list().unwrap(), ["iron", "zinc"]);
}

#[test]
fn root_entry_list_tells_item_folder_and_file_apart() {
	let (directory, store) = store();
	fs::create_dir_all(directory.path().join("zinc")).unwrap();
	fs::write(directory.path().join("zinc/item.toml"), "").unwrap();
	fs::create_dir_all(directory.path().join("Card")).unwrap();
	fs::write(directory.path().join("index.tsv"), "").unwrap();

	assert_eq!(
		store.root_entry_list().unwrap(),
		[
			RootEntry {
				kind: RootEntryKind::Folder,
				name: "Card".to_owned(),
			},
			RootEntry {
				kind: RootEntryKind::File,
				name: "index.tsv".to_owned(),
			},
			RootEntry {
				kind: RootEntryKind::Item,
				name: "zinc".to_owned(),
			},
		]
	);
}

#[test]
fn root_entry_list_of_absent_root_is_error() {
	let directory = tempfile::tempdir().unwrap();
	let root = directory.path().join("absent");

	assert_io_error(Store::new(root.clone()).root_entry_list(), &root);
}

#[test]
fn index_text_round_trips() {
	let (_directory, store) = store();

	store.write_index_text("id\n").unwrap();

	assert_eq!(store.index_text().unwrap(), "id\n");
}

#[test]
fn index_text_absent_is_error() {
	let (directory, store) = store();

	assert_io_error(store.index_text(), &directory.path().join("index.tsv"));
}

#[test]
fn item_text_round_trips() {
	let (_directory, store) = store();

	store.write_item_text("iron", "id = \"iron\"\n").unwrap();

	assert_eq!(store.item_text("iron").unwrap(), "id = \"iron\"\n");
}

#[test]
fn item_text_absent_is_no_item() {
	let (_directory, store) = store();

	assert_eq!(
		store.item_text("iron"),
		Err(Error::NoItem("iron".to_owned()))
	);
}

#[test]
fn item_text_rejects_invalid_utf8() {
	let (directory, store) = store();
	store.write("iron/item.toml", &[0xff, 0xfe]).unwrap();

	assert_eq!(
		store.item_text("iron"),
		Err(Error::Decode {
			path: directory.path().join("iron/item.toml")
		})
	);
}

#[test]
fn read_text_absent_is_none() {
	let (_directory, store) = store();

	assert_eq!(store.read_text("iron/progress.toml").unwrap(), None);
}

#[test]
fn read_text_present_is_text() {
	let (_directory, store) = store();
	store
		.write("iron/progress.toml", "W\u{f6}hler".as_bytes())
		.unwrap();

	assert_eq!(
		store.read_text("iron/progress.toml").unwrap(),
		Some("W\u{f6}hler".to_owned())
	);
}

#[test]
fn read_text_rejects_invalid_utf8() {
	let (directory, store) = store();
	store.write("iron/progress.toml", &[b'a', 0xe9]).unwrap();

	assert_eq!(
		store.read_text("iron/progress.toml"),
		Err(Error::Decode {
			path: directory.path().join("iron/progress.toml")
		})
	);
}

#[test]
fn read_text_of_directory_is_error() {
	let (directory, store) = store();
	fs::create_dir_all(directory.path().join("iron")).unwrap();

	assert_io_error(store.read_text("iron"), &directory.path().join("iron"));
}

#[test]
fn read_absent_is_none() {
	let (_directory, store) = store();

	assert_eq!(store.read("iron/image.jpg").unwrap(), None);
}

#[test]
fn read_present_is_some() {
	let (_directory, store) = store();
	store.write("iron/image.jpg", &[1, 2, 3]).unwrap();

	assert_eq!(store.read("iron/image.jpg").unwrap(), Some(vec![1, 2, 3]));
}

#[test]
fn read_directory_is_error() {
	let (directory, store) = store();
	fs::create_dir_all(directory.path().join("iron")).unwrap();

	assert_io_error(store.read("iron"), &directory.path().join("iron"));
}

#[test]
fn write_creates_parent() {
	let (directory, store) = store();

	store.write("a/b/c.bin", b"x").unwrap();

	assert_eq!(fs::read(directory.path().join("a/b/c.bin")).unwrap(), b"x");
}

#[test]
fn write_under_a_file_is_error() {
	let (directory, store) = store();
	fs::write(directory.path().join("file"), "").unwrap();

	assert_io_error(
		store.write("file/child", b"x"),
		&directory.path().join("file"),
	);
}

#[test]
fn remove_then_read_is_none() {
	let (_directory, store) = store();
	store.write("iron/image.jpg", b"x").unwrap();

	store.remove("iron/image.jpg").unwrap();

	assert_eq!(store.read("iron/image.jpg").unwrap(), None);
}

#[test]
fn remove_absent_is_error() {
	let (directory, store) = store();

	assert_io_error(store.remove("nothing"), &directory.path().join("nothing"));
}

#[test]
fn list_sorted() {
	let (_directory, store) = store();
	store.write("iron/b.txt", b"").unwrap();
	store.write("iron/a.txt", b"").unwrap();
	store.write("iron/sub/c.txt", b"").unwrap();

	assert_eq!(store.list("iron").unwrap(), ["a.txt", "b.txt"]);
}

#[test]
fn io_error_names_path() {
	let (directory, store) = store();

	let error = store.list("absent").unwrap_err();

	let expected = directory.path().join("absent");
	assert!(
		error
			.to_string()
			.starts_with(&format!("{}: ", expected.display()))
	);
}

#[test]
fn item_id_list_of_absent_root_is_error() {
	let directory = tempfile::tempdir().unwrap();
	let root = directory.path().join("absent");

	assert_io_error(Store::new(root.clone()).item_id_list(), &root);
}

#[test]
fn file_tree_lists_nested_files_sorted() {
	let (_directory, store) = store();
	store.write("anki/deck/b/lapse.toml", b"").unwrap();
	store.write("anki/deck/a/lapse.toml", b"").unwrap();
	store.write("anki/collection/review.toml", b"").unwrap();
	store.write("anki/synced.toml", b"").unwrap();

	assert_eq!(
		store.file_tree("anki/deck").unwrap(),
		["anki/deck/a/lapse.toml", "anki/deck/b/lapse.toml"]
	);
}

#[test]
fn file_tree_of_absent_dir_is_empty() {
	let (_directory, store) = store();

	assert_eq!(store.file_tree("anki/deck").unwrap(), Vec::<String>::new());
}

#[test]
fn file_tree_of_a_file_is_error() {
	let (directory, store) = store();
	store.write("anki", b"").unwrap();

	assert_io_error(store.file_tree("anki"), &directory.path().join("anki"));
}

#[test]
fn file_tree_with_unlistable_subdir_is_error() {
	let (directory, store) = store();
	store.write("anki/deck/chemistry/lapse.toml", b"").unwrap();
	let subdir = directory.path().join("anki/deck/chemistry");
	fs::set_permissions(&subdir, Permissions::from_mode(0o000)).unwrap();

	let result = store.file_tree("anki/deck");

	fs::set_permissions(&subdir, Permissions::from_mode(0o755)).unwrap();
	assert_io_error(result, &subdir);
}
