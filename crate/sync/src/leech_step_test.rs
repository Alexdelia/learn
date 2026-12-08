extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Collection as _, NewNote};
use chemistry::Chemistry;
use subject::Subject as _;
use test_support::{FakeCollection, FakeSubject};

use crate::error::Error;
use crate::leech_step::leech_list;
use crate::report::{Report, render_report};

fn add_note(collection: &FakeCollection, deck: &str, id: &str, tag_list: &[&str]) {
	collection.create_deck(deck).unwrap();
	let _note = collection
		.add_note(&NewNote {
			deck: deck.to_owned(),
			field: BTreeMap::from([("id".to_owned(), id.to_owned())]),
			model: "learn-chemistry".to_owned(),
			tag_list: tag_list.iter().map(|tag| (*tag).to_owned()).collect(),
		})
		.unwrap();
}

fn collection() -> FakeCollection {
	let collection = FakeCollection::new();
	collection
		.create_model(&anki::Model {
			css: String::new(),
			field_list: vec!["id".to_owned()],
			name: "learn-chemistry".to_owned(),
			template_list: vec![anki::Template {
				back: "{{id}}".to_owned(),
				front: "{{id}}".to_owned(),
				name: "fact".to_owned(),
			}],
		})
		.unwrap();
	collection
}

#[test]
fn leech_note_reported() {
	let collection = collection();
	add_note(&collection, "learn::chemistry", "iron", &["leech", "metal"]);
	add_note(&collection, "learn::chemistry", "gold", &["metal"]);
	add_note(&collection, "Other", "tin", &["leech"]);

	let leech = leech_list(&collection, &[Chemistry.name()]).unwrap();

	assert_eq!(leech, ["iron"]);
	let report = Report {
		leech,
		..Report::default()
	};
	assert_eq!(
		render_report(&report),
		"iron leech: rework its hook, picture or caption\n"
	);
}

#[test]
fn leech_without_id_is_named_by_note_id() {
	let collection = collection();
	add_note(&collection, "learn::chemistry", "", &["leech"]);

	let leech = leech_list(&collection, &[Chemistry.name()]).unwrap();

	assert_eq!(leech.len(), 1);
	assert!(leech[0].starts_with("note "));
}

#[test]
fn no_leech_no_line() {
	let collection = collection();
	add_note(&collection, "learn::chemistry", "iron", &["metal"]);

	let leech = leech_list(&collection, &[Chemistry.name()]).unwrap();

	assert_eq!(leech, Vec::<String>::new());
	assert_eq!(
		render_report(&Report {
			leech,
			..Report::default()
		}),
		"nothing to do\n"
	);
}

#[test]
fn leech_lookup_failure_is_error() {
	let collection = collection();
	collection.fail_call("find_notes", 0);

	assert!(matches!(
		leech_list(&collection, &[Chemistry.name()]),
		Err(Error::Anki(_))
	));
}

#[test]
fn leech_note_info_failure_is_error() {
	let collection = collection();
	collection.fail_call("notes_info", 0);

	assert!(matches!(
		leech_list(&collection, &[Chemistry.name()]),
		Err(Error::Anki(_))
	));
}

#[test]
fn leech_note_of_every_subject_deck_reported() {
	let collection = collection();
	add_note(&collection, "learn::alpha", "one", &["leech"]);
	add_note(&collection, "learn::beta", "two", &["leech"]);
	add_note(&collection, "learn::beta", "three", &["metal"]);
	add_note(&collection, "Other", "four", &["leech"]);
	let name_list = [FakeSubject::alpha().name(), FakeSubject::beta().name()];

	let leech = leech_list(&collection, &name_list).unwrap();

	assert_eq!(leech, ["one", "two"]);
}
