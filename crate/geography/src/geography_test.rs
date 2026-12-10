extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use anki::NoteInfo;
use store::Store;
use subject::{CardOrder, Error, ItemView, Subject as _, SubjectName};

use crate::geography::Geography;

#[test]
fn name_is_geography() {
	assert_eq!(
		Geography.name(),
		SubjectName {
			deck: "learn::geography",
			dir: "geography",
			model: "learn-geography",
		}
	);
}

#[test]
fn card_list_is_every_card_in_order() {
	assert_eq!(
		Geography.card_list(),
		[
			"flag_name",
			"map_name",
			"capital",
			"population",
			"name_map",
			"outline_name",
			"picture_name_3",
			"picture_name_4",
			"picture_name_5",
			"picture_name_6",
			"alpha_2",
			"alpha_2_name",
			"tld_name",
			"ioc_name",
			"script",
			"capital_name_1",
			"capital_name_2",
			"capital_name_3",
			"language",
			"religion",
			"currency",
			"status",
			"host",
			"host_population",
			"host_area",
		]
	);
}

#[test]
fn text_field_list_is_hook_captions_and_descriptions() {
	assert_eq!(
		Geography.text_field_list(),
		[
			"hook",
			"caption_1",
			"caption_2",
			"caption_3",
			"caption_4",
			"caption_5",
			"caption_6",
			"description_1",
			"description_2",
			"description_3",
			"description_4",
			"description_5",
			"description_6"
		]
	);
}

#[test]
fn pull_goes_through_the_trait() {
	let note = NoteInfo {
		card_list: Vec::new(),
		field: BTreeMap::from([("caption_3".to_owned(), "New".to_owned())]),
		model_name: "learn-geography".to_owned(),
		modified: 1,
		note_id: 1,
		tag_list: Vec::new(),
	};
	let text = "id = \"france\"\nkind = \"country\"\n\n[name]\nofficial = \"France\"\n\n[[picture]]\nslot = 3\nkind = \"landmark\"\nfile = \"picture-3.jpg\"\ncaption = \"Old\"\n";

	assert_eq!(
		Geography.pull(text, &note).unwrap(),
		text.replace("Old", "New")
	);
}

#[test]
fn load_goes_through_the_trait() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(Geography.load(&store).unwrap(), []);
}

fn france_view() -> ItemView {
	ItemView {
		field: BTreeMap::from([("picture_1".to_owned(), "<img>".to_owned())]),
		id: "france".to_owned(),
		media_list: Vec::new(),
		tag_list: Vec::new(),
		text: "id = \"france\"\nkind = \"country\"\n\n[name]\nofficial = \"France\"\n".to_owned(),
	}
}

#[test]
fn order_without_card_writes_nothing() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(
		Geography.order(&store, &[]).unwrap(),
		CardOrder::ByCard(BTreeMap::new())
	);
	assert_eq!(store.read_text("order.tsv").unwrap(), None);
}

#[test]
fn order_saves_and_returns_card_positions() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert_eq!(
		Geography.order(&store, &[france_view()]).unwrap(),
		CardOrder::ByCard(BTreeMap::from([(
			("france".to_owned(), "flag_name".to_owned()),
			1024
		)]))
	);
	assert_eq!(
		store.read_text("order.tsv").unwrap().unwrap(),
		"id\tcard\tposition\nfrance\tflag_name\t1024\n"
	);
}

#[test]
fn order_unchanged_leaves_file_untouched() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let text = "id\tcard\tposition\nfrance\tflag_name\t0007\n";
	store.write("order.tsv", text.as_bytes()).unwrap();

	let _order = Geography.order(&store, &[france_view()]).unwrap();

	assert_eq!(store.read_text("order.tsv").unwrap().unwrap(), text);
}

#[test]
fn order_rejects_unparsable_item() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let mut view = france_view();
	view.text = "not toml".to_owned();

	assert!(
		Geography
			.order(&store, &[view])
			.unwrap_err()
			.to_string()
			.starts_with("item: ")
	);
}

#[test]
fn order_rejects_unparsable_file() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	store.write("order.tsv", b"bad").unwrap();

	assert!(
		Geography
			.order(&store, &[france_view()])
			.unwrap_err()
			.to_string()
			.starts_with("order.tsv: ")
	);
}

#[test]
fn order_rejects_tab_in_id() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let mut view = france_view();
	view.id = "fr\tance".to_owned();

	assert!(
		Geography
			.order(&store, &[view])
			.unwrap_err()
			.to_string()
			.starts_with("order.tsv: ")
	);
}

#[test]
fn order_unwritable_is_error() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	fs::set_permissions(directory.path(), Permissions::from_mode(0o555)).unwrap();

	let result = Geography.order(&store, &[france_view()]);
	fs::set_permissions(directory.path(), Permissions::from_mode(0o755)).unwrap();

	assert!(matches!(result, Err(Error::Store(_))));
}

#[test]
fn hand_made_note_is_not_added() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let field = BTreeMap::from([("id".to_owned(), "france".to_owned())]);

	assert_eq!(
		Geography.adopt(&store, &field).unwrap(),
		Err("geography entries are created in the repo".to_owned())
	);
}
