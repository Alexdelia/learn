extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs;

use anki::{Collection as _, NewNote, NoteInfo};
use geography::{Geography, entry_seed};
use store::Store;
use subject::{CardOrder, Subject as _};
use test_support::FakeCollection;

use crate::report::{Adopted, NotAdded, Report};
use crate::state::State;
use crate::unknown_note_step::handle_note_list;

fn collection() -> FakeCollection {
	let collection = FakeCollection::new();
	collection
		.create_model(&anki::Model {
			css: String::new(),
			field_list: vec!["id".to_owned(), "name".to_owned()],
			name: "learn-geography".to_owned(),
			template_list: vec![anki::Template {
				back: "{{id}}".to_owned(),
				front: "{{id}}".to_owned(),
				name: "flag_name".to_owned(),
			}],
		})
		.unwrap();
	collection.create_deck("learn::geography").unwrap();
	collection
}

fn add(collection: &FakeCollection, id: &str, name: &str) -> NoteInfo {
	let note = collection
		.add_note(&NewNote {
			deck: "learn::geography".to_owned(),
			field: BTreeMap::from([
				("id".to_owned(), id.to_owned()),
				("name".to_owned(), name.to_owned()),
			]),
			model: "learn-geography".to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap();
	collection.notes_info(&[note]).unwrap().remove(0)
}

#[test]
fn adopts_geography_note_as_todo_entry() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let collection = collection();
	let note = add(&collection, "france", "France");
	let mut report = Report::default();

	let outcome = handle_note_list(
		&Geography,
		&collection,
		&store,
		&[&note],
		&State::default(),
		&mut report,
	);

	outcome.outcome.unwrap();
	assert_eq!(outcome.seen.keys().collect::<Vec<_>>(), ["france"]);
	assert_eq!(
		report,
		Report {
			adopted: vec![Adopted {
				id: "france".to_owned(),
				hint: "finish the todo entry in the repo, then learn check",
			}],
			..Report::default()
		}
	);
	assert_eq!(
		fs::read_to_string(directory.path().join("france/item.toml")).unwrap(),
		"id = \"france\"\nkind = \"country\"\ntags = [\"todo\"]\n\n[name]\nofficial = \"France\"\n"
	);
	assert!(!directory.path().join("index.tsv").exists());
}

#[test]
fn refuses_geography_note_without_name() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let collection = collection();
	let note = add(&collection, "france", "");
	let mut report = Report::default();

	let outcome = handle_note_list(
		&Geography,
		&collection,
		&store,
		&[&note],
		&State::default(),
		&mut report,
	);

	outcome.outcome.unwrap();
	assert_eq!(
		report,
		Report {
			not_added: vec![NotAdded {
				id: "france".to_owned(),
				reason: "no name".to_owned(),
			}],
			..Report::default()
		}
	);
	assert!(!directory.path().join("france").exists());
}

#[test]
fn adopted_entry_loads_and_orders_beside_existing_one() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	store
		.write_item_text("spain", &entry_seed("spain", "Spain").to_string())
		.unwrap();
	let collection = collection();
	let note = add(&collection, "france", "France");
	handle_note_list(
		&Geography,
		&collection,
		&store,
		&[&note],
		&State::default(),
		&mut Report::default(),
	)
	.outcome
	.unwrap();

	let view_list = Geography.load(&store).unwrap();
	let order = Geography.order(&store, &view_list).unwrap();

	assert_eq!(
		view_list
			.iter()
			.map(|view| view.id.as_str())
			.collect::<Vec<_>>(),
		["france", "spain"]
	);
	assert!(matches!(order, CardOrder::ByCard(_)));
}

#[test]
fn refuses_geography_note_named_like_an_entry() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	store
		.write_item_text("france", &entry_seed("france", "France").to_string())
		.unwrap();
	let collection = collection();
	let note = add(&collection, "republic", "France");
	let mut report = Report::default();

	handle_note_list(
		&Geography,
		&collection,
		&store,
		&[&note],
		&State::default(),
		&mut report,
	)
	.outcome
	.unwrap();

	assert_eq!(
		report.not_added,
		[NotAdded {
			id: "republic".to_owned(),
			reason: "official name France also used by france".to_owned(),
		}]
	);
	assert!(!directory.path().join("republic").exists());
}

#[test]
fn adopts_snake_case_geography_id() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let collection = collection();
	let note = add(&collection, "new_caledonia", "New Caledonia");
	let mut report = Report::default();

	handle_note_list(
		&Geography,
		&collection,
		&store,
		&[&note],
		&State::default(),
		&mut report,
	)
	.outcome
	.unwrap();

	assert_eq!(report.not_added, Vec::<NotAdded>::new());
	assert!(directory.path().join("new_caledonia/item.toml").exists());
}

#[test]
fn refuses_kebab_case_geography_id() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let collection = collection();
	let note = add(&collection, "new-caledonia", "New Caledonia");
	let mut report = Report::default();

	handle_note_list(
		&Geography,
		&collection,
		&store,
		&[&note],
		&State::default(),
		&mut report,
	)
	.outcome
	.unwrap();

	assert_eq!(
		report.not_added,
		[NotAdded {
			id: "new-caledonia".to_owned(),
			reason: "id is not snake_case (a-z, 0-9, words joined by single _)".to_owned(),
		}]
	);
	assert!(!directory.path().join("new-caledonia").exists());
}
