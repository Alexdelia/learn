use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use store::Store;
use subject::Error;

use crate::rank_input::{RankInput, rank_input};

fn repo(item_list: &[(&str, &str)]) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	for &(id, text) in item_list {
		fs::create_dir_all(directory.path().join(id)).unwrap();
		fs::write(directory.path().join(id).join("item.toml"), text).unwrap();
	}
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn item(id: &str, kind: &str, wikipedia: Option<&str>) -> String {
	let title = wikipedia.map_or_default(|found| format!("wikipedia = \"{found}\"\n"));
	format!("id = \"{id}\"\nkind = \"{kind}\"\n{title}\n[name]\nofficial = \"{id}\"\n")
}

fn entry(id: &str, kind: &str, wikipedia: &str) -> rank::Entry {
	rank::Entry {
		id: id.to_owned(),
		kind: kind.to_owned(),
		wikipedia: wikipedia.to_owned(),
	}
}

#[test]
fn titled_item_becomes_rank_entry_of_its_kind() {
	let (_directory, store) = repo(&[
		("france", &item("france", "country", Some("France"))),
		(
			"greenland",
			&item("greenland", "territory", Some("Greenland")),
		),
		(
			"kurdistan",
			&item("kurdistan", "movement", Some("Kurdistan")),
		),
	]);

	assert_eq!(
		rank_input(&store).unwrap(),
		RankInput {
			entry_list: vec![
				entry("france", "country", "France"),
				entry("greenland", "territory", "Greenland"),
				entry("kurdistan", "movement", "Kurdistan"),
			],
			skipped_id_list: Vec::new(),
		}
	);
}

#[test]
fn item_without_wikipedia_is_skipped_and_listed() {
	let (_directory, store) = repo(&[
		("france", &item("france", "country", Some("France"))),
		("morocco", &item("morocco", "country", None)),
	]);

	assert_eq!(
		rank_input(&store).unwrap(),
		RankInput {
			entry_list: vec![entry("france", "country", "France")],
			skipped_id_list: vec!["morocco".to_owned()],
		}
	);
}

#[test]
fn unparsable_item_is_an_item_error() {
	let (_directory, store) = repo(&[("france", "id = [")]);

	assert!(matches!(
		rank_input(&store),
		Err(Error::Item { id, message }) if id == "france" && !message.is_empty()
	));
}

#[test]
fn unlistable_store_is_a_store_error() {
	let directory = tempfile::tempdir().unwrap();
	let root = directory.path().join("file");
	fs::write(&root, "").unwrap();

	assert!(matches!(
		rank_input(&Store::new(root)),
		Err(Error::Store(_))
	));
}

#[test]
fn unreadable_item_is_a_store_error() {
	let (directory, store) = repo(&[("france", &item("france", "country", Some("France")))]);
	let path = directory.path().join("france/item.toml");
	fs::set_permissions(&path, Permissions::from_mode(0o200)).unwrap();

	let result = rank_input(&store);

	fs::set_permissions(&path, Permissions::from_mode(0o644)).unwrap();
	assert!(matches!(result, Err(Error::Store(_))));
}
