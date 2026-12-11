extern crate alloc;

use alloc::collections::BTreeMap;

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use store::Store;
use subject::{Adoption, Error};

use crate::adopt::adopt;
use crate::check::check_all;
use crate::entry_seed::entry_seed;
use crate::item::parse_item;
use crate::kind::Kind;
use crate::load::load_all;

fn field(id: &str, name: &str) -> BTreeMap<String, String> {
	[
		("id", id),
		("name", name),
		("capital", "Paris"),
		("hook", "typed in Anki"),
	]
	.into_iter()
	.map(|(key, value)| (key.to_owned(), value.to_owned()))
	.collect()
}

fn repo(entry_list: &[(&str, &str)]) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	for &(id, name) in entry_list {
		store
			.write_item_text(id, &entry_seed(id, name).to_string())
			.unwrap();
	}
	(directory, store)
}

fn adopted(field: &BTreeMap<String, String>) -> Adoption {
	let (_directory, store) = repo(&[]);
	adopt(&store, field).unwrap().unwrap()
}

fn reason(field: &BTreeMap<String, String>) -> String {
	let (_directory, store) = repo(&[]);
	adopt(&store, field).unwrap().unwrap_err()
}

#[test]
fn seeds_todo_entry_from_note() {
	let adoption = adopted(&field("france", "France"));

	assert_eq!(adoption.id, "france");
	assert_eq!(adoption.text, entry_seed("france", "France").to_string());
	assert_eq!(
		adoption.hint,
		"finish the todo entry in the repo, then learn check"
	);
	assert_eq!(adoption.index_write, None);
	assert_eq!(adoption.media_list, []);
	let item = parse_item(&adoption.text).unwrap();
	assert_eq!(item.kind, Kind::Country);
	assert_eq!(item.tag_list, ["todo"]);
	assert_eq!(item.name.official, "France");
}

#[test]
fn decodes_html_of_name_field() {
	let adoption = adopted(&field("st-kitts", " Saint Kitts &amp; Nevis<br>"));

	let item = parse_item(&adoption.text).unwrap();
	assert_eq!(item.name.official, "Saint Kitts & Nevis");
}

#[test]
fn refuses_note_without_name() {
	let without_field = BTreeMap::from([("id".to_owned(), "france".to_owned())]);

	assert_eq!(reason(&field("france", "")), "no name");
	assert_eq!(reason(&field("france", "<br>")), "no name");
	assert_eq!(reason(&without_field), "no name");
}

#[test]
fn refuses_note_without_id() {
	assert_eq!(reason(&field("", "France")), "no id");
}

#[test]
fn seed_loads() {
	let (_directory, store) = repo(&[]);
	let adoption = adopt(&store, &field("france", "France")).unwrap().unwrap();
	store.write_item_text(&adoption.id, &adoption.text).unwrap();

	let view_list = load_all(&store, "learn-geography").unwrap();
	let report = check_all(&store).unwrap();

	assert_eq!(view_list.len(), 1);
	assert_eq!(view_list[0].id, "france");
	assert_eq!(view_list[0].tag_list, ["todo"]);
	assert_eq!(view_list[0].field["name"], "France");
	assert_eq!(report.len(), 1);
	assert_eq!(report[0].1, Vec::<String>::new());
}

#[test]
fn refuses_name_of_existing_entry() {
	let (_directory, store) = repo(&[("france", "France"), ("spain", "Spain")]);

	assert_eq!(
		adopt(&store, &field("republic", "France"))
			.unwrap()
			.unwrap_err(),
		"official name France also used by france"
	);
	assert_eq!(
		adopt(&store, &field("republic", "Portugal"))
			.unwrap()
			.unwrap()
			.id,
		"republic"
	);
}

#[test]
fn entry_that_does_not_parse_owns_no_name() {
	let (directory, store) = repo(&[]);
	fs::create_dir_all(directory.path().join("broken")).unwrap();
	fs::write(directory.path().join("broken/item.toml"), "not toml [").unwrap();

	assert_eq!(
		adopt(&store, &field("france", "France"))
			.unwrap()
			.unwrap()
			.id,
		"france"
	);
}

#[test]
fn unreadable_entry_is_error() {
	let (directory, store) = repo(&[("france", "France")]);
	let item = directory.path().join("france/item.toml");
	fs::set_permissions(&item, Permissions::from_mode(0o000)).unwrap();

	let result = adopt(&store, &field("republic", "Republic"));
	fs::set_permissions(&item, Permissions::from_mode(0o644)).unwrap();

	assert!(matches!(result, Err(Error::Store(_))));
}

#[test]
fn unreadable_root_is_error() {
	let (directory, store) = repo(&[]);
	fs::set_permissions(directory.path(), Permissions::from_mode(0o000)).unwrap();

	let result = adopt(&store, &field("france", "France"));
	fs::set_permissions(directory.path(), Permissions::from_mode(0o755)).unwrap();

	assert!(matches!(result, Err(Error::Store(_))));
}
