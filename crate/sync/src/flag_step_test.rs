extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{CardInfo, Collection as _, Flag, Model, NewNote, Template};
use test_support::FakeCollection;

use crate::error::Error;
use crate::flag_step::settle_flag;

const CARD_NAME_LIST: [&str; 1] = ["fact"];

fn collection_with_card() -> (FakeCollection, u64) {
	let collection = FakeCollection::new();
	collection
		.create_model(&Model {
			css: String::new(),
			field_list: vec!["id".to_owned()],
			name: "learn-chemistry".to_owned(),
			template_list: vec![Template {
				back: "{{id}}".to_owned(),
				front: "{{id}}".to_owned(),
				name: "fact".to_owned(),
			}],
		})
		.unwrap();
	collection.create_deck("learn::chemistry").unwrap();
	let note = collection
		.add_note(&NewNote {
			deck: "learn::chemistry".to_owned(),
			field: BTreeMap::from([("id".to_owned(), "gold".to_owned())]),
			model: "learn-chemistry".to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap();
	let card = collection.notes_info(&[note]).unwrap()[0].card_list[0];
	(collection, card)
}

fn card_list(collection: &FakeCollection, card: u64) -> Vec<CardInfo> {
	collection.cards_info(&[card]).unwrap()
}

fn fact(flag: Flag) -> BTreeMap<String, Flag> {
	BTreeMap::from([("fact".to_owned(), flag)])
}

#[test]
fn pull_returns_anki_flag_without_write() {
	let (collection, card) = collection_with_card();
	collection.flag_card(card, Some(Flag::Blue));
	collection.fail_call("set_card_flag", 0);

	let written = settle_flag(
		&collection,
		&card_list(&collection, card),
		&CARD_NAME_LIST,
		&fact(Flag::Red),
		&fact(Flag::Red),
	)
	.unwrap();

	assert_eq!(written, fact(Flag::Blue));
	assert_eq!(collection.flag_of(card), Some(Flag::Blue));
}

#[test]
fn push_sets_anki_flag() {
	let (collection, card) = collection_with_card();

	let written = settle_flag(
		&collection,
		&card_list(&collection, card),
		&CARD_NAME_LIST,
		&fact(Flag::Green),
		&BTreeMap::new(),
	)
	.unwrap();

	assert_eq!(written, fact(Flag::Green));
	assert_eq!(collection.flag_of(card), Some(Flag::Green));
}

#[test]
fn push_of_removal_clears_anki_flag() {
	let (collection, card) = collection_with_card();
	collection.flag_card(card, Some(Flag::Red));

	let written = settle_flag(
		&collection,
		&card_list(&collection, card),
		&CARD_NAME_LIST,
		&BTreeMap::new(),
		&fact(Flag::Red),
	)
	.unwrap();

	assert_eq!(written, BTreeMap::new());
	assert_eq!(collection.flag_of(card), None);
}

#[test]
fn keep_returns_repo_flag() {
	let (collection, card) = collection_with_card();
	collection.flag_card(card, Some(Flag::Pink));
	collection.fail_call("set_card_flag", 0);

	let written = settle_flag(
		&collection,
		&card_list(&collection, card),
		&CARD_NAME_LIST,
		&fact(Flag::Pink),
		&BTreeMap::new(),
	)
	.unwrap();

	assert_eq!(written, fact(Flag::Pink));
}

#[test]
fn card_without_name_is_skipped() {
	let (collection, card) = collection_with_card();
	collection.flag_card(card, Some(Flag::Red));

	let written = settle_flag(
		&collection,
		&card_list(&collection, card),
		&[],
		&BTreeMap::new(),
		&BTreeMap::new(),
	)
	.unwrap();

	assert_eq!(written, BTreeMap::new());
	assert_eq!(collection.flag_of(card), Some(Flag::Red));
}

#[test]
fn failed_push_is_error() {
	let (collection, card) = collection_with_card();
	collection.fail_call("set_card_flag", 0);

	let result = settle_flag(
		&collection,
		&card_list(&collection, card),
		&CARD_NAME_LIST,
		&fact(Flag::Green),
		&BTreeMap::new(),
	);

	assert!(matches!(result, Err(Error::Anki(_))));
}
