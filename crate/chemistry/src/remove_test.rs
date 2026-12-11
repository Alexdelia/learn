use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use store::Store;
use subject::{Error, Subject as _};

use crate::chemistry::Chemistry;

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	iron\telement\tIron\tFe\t26\tIron\n\
	gold\telement\tGold\tAu\t79\tGold\n";
const RANK: &str = "id\tkind\tviews\trank\tfirst\tlast\n\
	iron\telement\t10\t1\t2025-11-01\t2026-10-31\n\
	gold\telement\t8\t2\t2025-11-01\t2026-10-31\n";

fn repo(index: Option<&str>, rank: Option<&str>) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let root = directory.path();
	fs::create_dir_all(root.join("iron/picture")).unwrap();
	fs::write(root.join("iron/item.toml"), "id = \"iron\"\n").unwrap();
	fs::write(root.join("iron/picture/a.jpg"), "x").unwrap();
	fs::create_dir_all(root.join("gold")).unwrap();
	fs::write(root.join("gold/item.toml"), "id = \"gold\"\n").unwrap();
	for (name, content) in [("index.tsv", index), ("rank.tsv", rank)] {
		if let Some(text) = content {
			fs::write(root.join(name), text).unwrap();
		}
	}
	let store = Store::new(root.to_path_buf());
	(directory, store)
}

fn text(directory: &tempfile::TempDir, name: &str) -> String {
	fs::read_to_string(directory.path().join(name)).unwrap()
}

#[test]
fn removes_folder_and_index_and_rank_rows() {
	let (directory, store) = repo(Some(INDEX), Some(RANK));

	Chemistry.remove(&store, "iron").unwrap();

	assert!(!directory.path().join("iron").exists());
	assert!(directory.path().join("gold/item.toml").exists());
	assert_eq!(
		text(&directory, "index.tsv"),
		"id\tkind\tname\tsymbol\tnumber\twikipedia\ngold\telement\tGold\tAu\t79\tGold\n"
	);
	assert_eq!(
		text(&directory, "rank.tsv"),
		"id\tkind\tviews\trank\tfirst\tlast\ngold\telement\t8\t2\t2025-11-01\t2026-10-31\n"
	);
}

#[test]
fn missing_rank_row_is_fine() {
	let rank = "id\tkind\tviews\trank\tfirst\tlast\n\
		gold\telement\t8\t2\t2025-11-01\t2026-10-31\n";
	let (directory, store) = repo(Some(INDEX), Some(rank));

	Chemistry.remove(&store, "iron").unwrap();

	assert!(!directory.path().join("iron").exists());
	assert_eq!(text(&directory, "rank.tsv"), rank);
}

#[test]
fn missing_tables_are_fine() {
	let (directory, store) = repo(None, None);

	Chemistry.remove(&store, "iron").unwrap();

	assert!(!directory.path().join("iron").exists());
	assert!(!directory.path().join("index.tsv").exists());
	assert!(!directory.path().join("rank.tsv").exists());
}

#[test]
fn unknown_item_is_error_and_leaves_tables() {
	let (directory, store) = repo(Some(INDEX), Some(RANK));

	let error = Chemistry.remove(&store, "zinc").unwrap_err();

	assert_eq!(error, Error::Store(store::Error::NoItem("zinc".to_owned())));
	assert_eq!(text(&directory, "index.tsv"), INDEX);
	assert_eq!(text(&directory, "rank.tsv"), RANK);
}

#[test]
fn unparsable_index_is_error() {
	let (directory, store) = repo(Some("wrong\n"), None);

	let error = Chemistry.remove(&store, "iron").unwrap_err();

	assert!(error.to_string().starts_with("index.tsv: "), "{error}");
	assert!(directory.path().join("iron/item.toml").exists());
}
#[test]
fn unparsable_rank_is_error() {
	let (directory, store) = repo(Some(INDEX), Some("wrong\n"));

	let error = Chemistry.remove(&store, "iron").unwrap_err();

	assert!(error.to_string().starts_with("rank.tsv: "), "{error}");
	assert!(directory.path().join("iron/item.toml").exists());
}
#[test]
fn undecodable_table_is_error() {
	let (directory, store) = repo(None, None);
	fs::write(directory.path().join("index.tsv"), [0xff_u8]).unwrap();

	let error = Chemistry.remove(&store, "iron").unwrap_err();

	assert!(error.to_string().contains("not valid UTF-8"), "{error}");
	assert!(directory.path().join("iron/item.toml").exists());
}
#[test]
fn unwritable_table_is_error() {
	let (directory, store) = repo(Some(INDEX), None);
	let path = directory.path().join("index.tsv");
	fs::set_permissions(&path, Permissions::from_mode(0o444)).unwrap();

	let error = Chemistry.remove(&store, "iron").unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with(&format!("{}: ", path.display())),
		"{error}"
	);
	assert!(directory.path().join("iron/item.toml").exists());
}
#[test]
fn missing_index_row_is_fine() {
	let index = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
		gold\telement\tGold\tAu\t79\tGold\n";
	let (directory, store) = repo(Some(index), None);

	Chemistry.remove(&store, "iron").unwrap();

	assert!(!directory.path().join("iron").exists());
	assert_eq!(text(&directory, "index.tsv"), index);
}

#[test]
fn undeletable_folder_is_error() {
	let (directory, store) = repo(None, None);
	fs::set_permissions(directory.path(), Permissions::from_mode(0o555)).unwrap();

	let error = Chemistry.remove(&store, "iron").unwrap_err();

	fs::set_permissions(directory.path(), Permissions::from_mode(0o755)).unwrap();
	assert!(
		error
			.to_string()
			.starts_with(&format!("{}: ", directory.path().join("iron").display())),
		"{error}"
	);
}
