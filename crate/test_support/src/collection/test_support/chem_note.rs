extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Collection as _, NewNote};

use crate::collection::FakeCollection;
use crate::collection::test_support::chem_model::model;

pub(crate) fn field(name: &str, symbol: &str) -> BTreeMap<String, String> {
	BTreeMap::from([
		("name".to_owned(), name.to_owned()),
		("symbol".to_owned(), symbol.to_owned()),
	])
}

pub(crate) fn new_note(name: &str, symbol: &str) -> NewNote {
	NewNote {
		deck: "Chem".to_owned(),
		model: "Chem".to_owned(),
		field: field(name, symbol),
		tag_list: vec!["a".to_owned()],
	}
}

pub(crate) fn ord_list(fake: &FakeCollection, note: u64) -> Vec<u32> {
	let card_list = fake.notes_info(&[note]).unwrap()[0].card_list.clone();
	fake.cards_info(&card_list)
		.unwrap()
		.iter()
		.map(|card| card.ord)
		.collect()
}

pub(crate) fn ready() -> FakeCollection {
	let fake = FakeCollection::new();
	fake.create_deck("Chem").unwrap();
	fake.create_model(&model()).unwrap();
	fake
}
