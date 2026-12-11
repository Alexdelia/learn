use std::fs;

use store::Store;

use crate::index_read::read_index;
use crate::kind::Kind;

fn store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn read_index_reads_index_file() {
	let (directory, store) = store();
	fs::write(
		directory.path().join("index.tsv"),
		"id\tkind\tname\tsymbol\tnumber\twikipedia\nx\telement\tX\t\t\tX\n",
	)
	.unwrap();

	let entry_list = read_index(&store).unwrap();

	assert_eq!(entry_list.len(), 1);
	assert_eq!(entry_list[0].kind, Kind::Element);
}

#[test]
fn read_index_absent_is_error() {
	let (directory, store) = store();

	let error = read_index(&store).unwrap_err();

	assert!(error.to_string().starts_with(&format!(
		"{}: ",
		directory.path().join("index.tsv").display()
	)));
}

#[test]
fn read_index_bad_text_is_parse_error() {
	let (directory, store) = store();
	fs::write(directory.path().join("index.tsv"), "nope\n").unwrap();

	assert!(
		read_index(&store)
			.unwrap_err()
			.to_string()
			.starts_with("index.tsv: ")
	);
}
