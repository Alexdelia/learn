use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use store::Store;

use crate::error::Error;
use crate::remove::remove;

const RANK: &str = "id\tkind\tviews\trank\tfirst\tlast\n\
	gold\telement\t10\t1\t2025-11-01\t2026-10-31\n\
	iron\telement\t8\t2\t2025-11-01\t2026-10-31\n";

fn store(rank: Option<&str>) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	if let Some(text) = rank {
		fs::write(directory.path().join("rank.tsv"), text).unwrap();
	}
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn rank_text(directory: &tempfile::TempDir) -> String {
	fs::read_to_string(directory.path().join("rank.tsv")).unwrap()
}

#[test]
fn remove_drops_the_row_of_the_id() {
	let (directory, store) = store(Some(RANK));

	remove(&store, "gold").unwrap();

	assert_eq!(
		rank_text(&directory),
		"id\tkind\tviews\trank\tfirst\tlast\niron\telement\t8\t2\t2025-11-01\t2026-10-31\n"
	);
}

#[test]
fn remove_of_absent_id_leaves_file_untouched() {
	let (directory, store) = store(Some(RANK));

	remove(&store, "zinc").unwrap();

	assert_eq!(rank_text(&directory), RANK);
}

#[test]
fn remove_without_rank_file_is_fine() {
	let (directory, store) = store(None);

	remove(&store, "gold").unwrap();

	assert!(!directory.path().join("rank.tsv").exists());
}

#[test]
fn remove_of_last_row_deletes_the_file() {
	let (directory, store) = store(Some(
		"id\tkind\tviews\trank\tfirst\tlast\ngold\telement\t10\t1\t2025-11-01\t2026-10-31\n",
	));

	remove(&store, "gold").unwrap();

	assert!(!directory.path().join("rank.tsv").exists());
}

#[test]
fn remove_of_unparsable_file_is_parse_error() {
	let (_directory, store) = store(Some("wrong\n"));

	assert!(matches!(remove(&store, "gold"), Err(Error::Parse(_))));
}

#[test]
fn remove_from_unwritable_file_is_store_error() {
	let (directory, store) = store(Some(RANK));
	let path = directory.path().join("rank.tsv");
	fs::set_permissions(&path, Permissions::from_mode(0o444)).unwrap();

	let error = remove(&store, "gold").unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with(&format!("{}: ", path.display())),
		"{error}"
	);
}

fn without_id(text: &str, id: &str) -> String {
	let prefix = format!("{id}\t");
	text.split_inclusive('\n')
		.filter(|line| !line.starts_with(&prefix))
		.collect()
}

fn second_row_id(text: &str) -> &str {
	text.lines()
		.nth(2)
		.and_then(|line| line.split('\t').next())
		.unwrap()
}

#[test]
fn remove_from_real_files_changes_only_the_row_of_the_id() {
	for real in [
		include_str!("../../../chemistry/rank.tsv"),
		include_str!("../../../geography/rank.tsv"),
	] {
		let (directory, store) = store(Some(real));
		let id = second_row_id(real);

		remove(&store, id).unwrap();

		assert_eq!(rank_text(&directory), without_id(real, id));
	}
}
