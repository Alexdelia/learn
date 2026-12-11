use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use store::Store;
use subject::{Error, Subject as _};

use crate::geography::Geography;

const ORDER: &str = "id\tcard\tposition\n\
	france\tcapital\t1024\n\
	denmark\tflag_name\t2048\n\
	france\tflag_name\t3072\n";
const RANK: &str = "id\tkind\tviews\trank\tfirst\tlast\n\
	france\tcountry\t10\t1\t2025-11-01\t2026-10-31\n\
	denmark\tcountry\t8\t2\t2025-11-01\t2026-10-31\n";

fn repo(order: Option<&str>, rank: Option<&str>) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let root = directory.path();
	fs::create_dir_all(root.join("france/picture")).unwrap();
	fs::write(root.join("france/item.toml"), "id = \"france\"\n").unwrap();
	fs::write(root.join("france/picture/flag.svg"), "x").unwrap();
	fs::create_dir_all(root.join("denmark")).unwrap();
	fs::write(root.join("denmark/item.toml"), "id = \"denmark\"\n").unwrap();
	for (name, content) in [("order.tsv", order), ("rank.tsv", rank)] {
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
fn removes_folder_rank_and_order_rows() {
	let (directory, store) = repo(Some(ORDER), Some(RANK));

	Geography.remove(&store, "france").unwrap();

	assert!(!directory.path().join("france").exists());
	assert!(directory.path().join("denmark/item.toml").exists());
	assert_eq!(
		text(&directory, "order.tsv"),
		"id\tcard\tposition\ndenmark\tflag_name\t2048\n"
	);
	assert_eq!(
		text(&directory, "rank.tsv"),
		"id\tkind\tviews\trank\tfirst\tlast\ndenmark\tcountry\t8\t2\t2025-11-01\t2026-10-31\n"
	);
}

#[test]
fn order_without_a_row_of_the_id_is_left_untouched() {
	let order = "id\tcard\tposition\ndenmark\tflag_name\t2048\n";
	let (directory, store) = repo(Some(order), None);

	Geography.remove(&store, "france").unwrap();

	assert!(!directory.path().join("france").exists());
	assert_eq!(text(&directory, "order.tsv"), order);
}

#[test]
fn missing_tables_are_fine() {
	let (directory, store) = repo(None, None);

	Geography.remove(&store, "france").unwrap();

	assert!(!directory.path().join("france").exists());
	assert!(!directory.path().join("order.tsv").exists());
	assert!(!directory.path().join("rank.tsv").exists());
}

#[test]
fn unknown_item_is_error_and_leaves_tables() {
	let (directory, store) = repo(Some(ORDER), Some(RANK));

	let error = Geography.remove(&store, "spain").unwrap_err();

	assert_eq!(
		error,
		Error::Store(store::Error::NoItem("spain".to_owned()))
	);
	assert_eq!(text(&directory, "order.tsv"), ORDER);
	assert_eq!(text(&directory, "rank.tsv"), RANK);
}

#[test]
fn unparsable_order_is_error() {
	let (directory, store) = repo(Some("wrong\n"), None);

	let error = Geography.remove(&store, "france").unwrap_err();

	assert!(error.to_string().starts_with("order.tsv: "), "{error}");
	assert!(directory.path().join("france/item.toml").exists());
}
#[test]
fn unparsable_rank_is_error() {
	let (directory, store) = repo(Some(ORDER), Some("wrong\n"));

	let error = Geography.remove(&store, "france").unwrap_err();

	assert!(error.to_string().starts_with("rank.tsv: "), "{error}");
	assert!(directory.path().join("france/item.toml").exists());
}
#[test]
fn undecodable_table_is_error() {
	let (directory, store) = repo(None, None);
	fs::write(directory.path().join("order.tsv"), [0xff_u8]).unwrap();

	let error = Geography.remove(&store, "france").unwrap_err();

	assert!(error.to_string().contains("not valid UTF-8"), "{error}");
	assert!(directory.path().join("france/item.toml").exists());
}
#[test]
fn unwritable_table_is_error() {
	let (directory, store) = repo(Some(ORDER), None);
	let path = directory.path().join("order.tsv");
	fs::set_permissions(&path, Permissions::from_mode(0o444)).unwrap();

	let error = Geography.remove(&store, "france").unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with(&format!("{}: ", path.display())),
		"{error}"
	);
	assert!(directory.path().join("france/item.toml").exists());
}

#[test]
fn removal_from_the_real_order_changes_only_the_rows_of_the_id() {
	let real = include_str!("../../../geography/order.tsv");
	let id = real
		.lines()
		.nth(2)
		.and_then(|line| line.split('\t').next())
		.unwrap();
	let (directory, store) = repo(Some(real), None);
	fs::create_dir_all(directory.path().join(id)).unwrap();
	fs::write(directory.path().join(id).join("item.toml"), "").unwrap();
	let prefix = format!("{id}\t");
	let expected: String = real
		.split_inclusive('\n')
		.filter(|line| !line.starts_with(&prefix))
		.collect();

	Geography.remove(&store, id).unwrap();

	assert_eq!(text(&directory, "order.tsv"), expected);
}

#[test]
fn undeletable_folder_is_error() {
	let (directory, store) = repo(None, None);
	fs::set_permissions(directory.path(), Permissions::from_mode(0o555)).unwrap();

	let error = Geography.remove(&store, "france").unwrap_err();

	fs::set_permissions(directory.path(), Permissions::from_mode(0o755)).unwrap();
	assert!(
		error
			.to_string()
			.starts_with(&format!("{}: ", directory.path().join("france").display())),
		"{error}"
	);
}
