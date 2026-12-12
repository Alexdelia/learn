extern crate alloc;

use alloc::collections::BTreeMap;
use std::path::PathBuf;

use anki::{Collection as _, Model, NewNote, Template};
use store::Store;
use subject::{CardOrder, Error as SubjectError, ItemView, SubjectName};
use test_support::{FakeCollection, FakeSubject};

use crate::error::Error;
use crate::load::Loaded;
use crate::order_step::order_new_card;
use crate::progress_step::Outcome;
use crate::repo_progress::RepoProgress;

const NAME: SubjectName = SubjectName {
	deck: "learn::fake",
	dir: "fake",
	model: "learn-fake",
};

struct Scene {
	collection: FakeCollection,
	loaded_list: Vec<Loaded>,
	outcome_map: BTreeMap<String, Outcome>,
}

fn template(name: &str) -> Template {
	Template {
		back: "{{id}}".to_owned(),
		front: "{{id}}".to_owned(),
		name: name.to_owned(),
	}
}

fn loaded(id: &str) -> Loaded {
	Loaded {
		progress: RepoProgress {
			flag: BTreeMap::new(),
			mastered: None,
			text: None,
		},
		view: ItemView {
			field: BTreeMap::new(),
			id: id.to_owned(),
			media_list: Vec::new(),
			tag_list: Vec::new(),
			text: String::new(),
		},
	}
}

fn scene(id_list: &[&str]) -> Scene {
	let collection = FakeCollection::new();
	collection
		.create_model(&Model {
			css: String::new(),
			field_list: vec!["id".to_owned()],
			name: "learn-fake".to_owned(),
			template_list: vec![template("flag"), template("map")],
		})
		.unwrap();
	collection.create_deck("learn::fake").unwrap();
	let mut outcome_map = BTreeMap::new();
	for id in id_list {
		let note = collection
			.add_note(&NewNote {
				deck: "learn::fake".to_owned(),
				field: BTreeMap::from([("id".to_owned(), (*id).to_owned())]),
				model: "learn-fake".to_owned(),
				tag_list: Vec::new(),
			})
			.unwrap();
		let card_id_list = collection.notes_info(&[note]).unwrap()[0].card_list.clone();
		let _previous = outcome_map.insert(
			(*id).to_owned(),
			Outcome {
				card_list: collection.cards_info(&card_id_list).unwrap(),
				flag: BTreeMap::new(),
				mastered: false,
				modified: None,
			},
		);
	}
	Scene {
		collection,
		loaded_list: id_list.iter().map(|id| loaded(id)).collect(),
		outcome_map,
	}
}

fn order(scene: &Scene, order: Result<CardOrder, SubjectError>) -> Result<(), Error> {
	order_new_card(
		&scene.collection,
		&FakeSubject::named(NAME).with_order(order),
		&Store::new(PathBuf::new()),
		&scene.loaded_list,
		&scene.outcome_map,
	)
}

fn position_list(scene: &Scene, id: &str) -> Vec<Option<u32>> {
	scene.outcome_map[id]
		.card_list
		.iter()
		.map(|card| scene.collection.position(card.card_id))
		.collect()
}

#[test]
fn by_note_gives_every_new_card_of_a_note_its_position() {
	let scene = scene(&["a", "b"]);
	let by_note = CardOrder::ByNote(BTreeMap::from([("a".to_owned(), 4), ("b".to_owned(), 9)]));

	order(&scene, Ok(by_note)).unwrap();

	assert_eq!(position_list(&scene, "a"), [Some(4), Some(4)]);
	assert_eq!(position_list(&scene, "b"), [Some(9), Some(9)]);
}

#[test]
fn by_note_without_position_goes_first() {
	let scene = scene(&["a"]);
	scene
		.collection
		.set_new_position(scene.outcome_map["a"].card_list[0].card_id, 7)
		.unwrap();

	order(&scene, Ok(CardOrder::ByNote(BTreeMap::new()))).unwrap();

	assert_eq!(position_list(&scene, "a"), [Some(0), Some(0)]);
}

#[test]
fn by_card_positions_each_card() {
	let scene = scene(&["a"]);
	let by_card = CardOrder::ByCard(BTreeMap::from([
		(("a".to_owned(), "flag".to_owned()), 5),
		(("a".to_owned(), "map".to_owned()), 2),
	]));

	order(&scene, Ok(by_card)).unwrap();

	assert_eq!(position_list(&scene, "a"), [Some(5), Some(2)]);
}

#[test]
fn by_card_skips_card_without_position() {
	let scene = scene(&["a"]);
	let by_card = CardOrder::ByCard(BTreeMap::from([(("a".to_owned(), "map".to_owned()), 6)]));
	let flag = scene.outcome_map["a"].card_list[0].card_id;
	scene.collection.set_new_position(flag, 8).unwrap();

	order(&scene, Ok(by_card)).unwrap();

	assert_eq!(position_list(&scene, "a"), [Some(8), Some(6)]);
}

#[test]
fn by_card_skips_card_whose_ord_has_no_name() {
	let mut scene = scene(&["a"]);
	scene.outcome_map.get_mut("a").unwrap().card_list[1].ord = 9;
	let by_card = CardOrder::ByCard(BTreeMap::from([
		(("a".to_owned(), "flag".to_owned()), 5),
		(("a".to_owned(), "map".to_owned()), 6),
	]));

	order(&scene, Ok(by_card)).unwrap();

	assert_eq!(position_list(&scene, "a"), [Some(5), None]);
}

#[test]
fn by_card_skips_card_already_at_its_position() {
	let scene = scene(&["a"]);
	let due = scene.outcome_map["a"].card_list[0].due;
	let by_card = CardOrder::ByCard(BTreeMap::from([(
		("a".to_owned(), "flag".to_owned()),
		u32::try_from(due).unwrap(),
	)]));

	order(&scene, Ok(by_card)).unwrap();

	assert_eq!(position_list(&scene, "a"), [None, None]);
}

#[test]
fn order_error_is_returned() {
	let scene = scene(&["a"]);

	assert_eq!(
		order(&scene, Err(SubjectError::Load("rank broke".to_owned()))),
		Err(Error::Subject(SubjectError::Load("rank broke".to_owned())))
	);
}

#[test]
fn anki_failure_is_returned() {
	let scene = scene(&["a"]);
	scene.collection.fail_call("set_new_position", 0);

	let result = order(
		&scene,
		Ok(CardOrder::ByNote(BTreeMap::from([("a".to_owned(), 4)]))),
	);

	assert!(matches!(result, Err(Error::Anki(_))));
}

#[test]
fn by_card_anki_failure_is_returned() {
	let scene = scene(&["a"]);
	scene.collection.fail_call("set_new_position", 0);
	let by_card = CardOrder::ByCard(BTreeMap::from([(("a".to_owned(), "flag".to_owned()), 5)]));

	let result = order(&scene, Ok(by_card));

	assert!(matches!(result, Err(Error::Anki(_))));
}
