use std::fs;

use item::Kind;
use store::Store;

use crate::error::Error;
use crate::load::load;

const RANK: &str = "id\tkind\tviews\trank\tfirst\tlast\n\
	gold\telement\t10\t1\t2025-11-01\t2026-10-31\n";

fn store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn absent_rank_file_is_none() {
	let (_directory, store) = store();

	assert_eq!(load(&store).unwrap(), None);
}

#[test]
fn present_rank_file_is_parsed() {
	let (directory, store) = store();
	fs::write(directory.path().join("rank.tsv"), RANK).unwrap();

	let file = load(&store).unwrap().unwrap();

	assert_eq!(file.total(Kind::Element), 1);
	assert_eq!(file.get("gold").unwrap().rank, 1);
}

#[test]
fn invalid_utf8_rank_file_is_store_error() {
	let (directory, store) = store();
	let path = directory.path().join("rank.tsv");
	fs::write(&path, [0xff_u8]).unwrap();

	assert_eq!(
		load(&store),
		Err(Error::Store(store::Error::Decode { path }))
	);
}

#[test]
fn unparsable_rank_file_is_parse_error() {
	let (directory, store) = store();
	fs::write(directory.path().join("rank.tsv"), "wrong\n").unwrap();

	assert!(matches!(load(&store), Err(Error::Parse(_))));
}
