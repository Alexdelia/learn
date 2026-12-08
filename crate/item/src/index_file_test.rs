use std::fs;

use store::Store;

use crate::index_file::{INDEX_FILE, index_text};

fn store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn index_file_is_index_tsv() {
	assert_eq!(INDEX_FILE, "index.tsv");
}

#[test]
fn index_text_reads_the_file() {
	let (directory, store) = store();
	fs::write(directory.path().join("index.tsv"), "id\n").unwrap();

	assert_eq!(index_text(&store).unwrap(), "id\n");
}

#[test]
fn index_text_absent_is_error() {
	let (directory, store) = store();

	let error = index_text(&store).unwrap_err();

	assert!(error.to_string().starts_with(&format!(
		"{}: ",
		directory.path().join("index.tsv").display()
	)));
}
