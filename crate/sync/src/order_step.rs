extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{CardInfo, Collection};
use store::Store;
use subject::{CardOrder, ItemView, Subject};

use crate::error::Error;
use crate::load::Loaded;
use crate::progress_step::Outcome;

pub(crate) fn order_new_card(
	collection: &dyn Collection,
	subject: &dyn Subject,
	store: &Store,
	loaded_list: &[Loaded],
	outcome_map: &BTreeMap<String, Outcome>,
) -> Result<(), Error> {
	let view_list: Vec<ItemView> = loaded_list
		.iter()
		.map(|loaded| loaded.view.clone())
		.collect();
	match subject.order(store, &view_list)? {
		CardOrder::ByNote(position_map) => order_by_note(collection, &position_map, outcome_map),
		CardOrder::ByCard(position_map) => {
			order_by_card(collection, subject.card_list(), &position_map, outcome_map)
		}
	}
}

fn order_by_note(
	collection: &dyn Collection,
	position_map: &BTreeMap<String, u32>,
	outcome_map: &BTreeMap<String, Outcome>,
) -> Result<(), Error> {
	for (id, outcome) in outcome_map {
		let position = position_map.get(id).copied().unwrap_or_default();
		for card in new_card_list(outcome) {
			place(collection, card, position)?;
		}
	}
	Ok(())
}

fn order_by_card(
	collection: &dyn Collection,
	card_name_list: &[&str],
	position_map: &BTreeMap<(String, String), u32>,
	outcome_map: &BTreeMap<String, Outcome>,
) -> Result<(), Error> {
	for (id, outcome) in outcome_map {
		for card in new_card_list(outcome) {
			let position = usize::try_from(card.ord)
				.ok()
				.and_then(|ord| card_name_list.get(ord))
				.and_then(|name| position_map.get(&(id.clone(), (*name).to_owned())));
			if let Some(found) = position {
				place(collection, card, *found)?;
			}
		}
	}
	Ok(())
}

fn new_card_list(outcome: &Outcome) -> impl Iterator<Item = &CardInfo> {
	outcome.card_list.iter().filter(|card| card.new)
}

fn place(collection: &dyn Collection, card: &CardInfo, position: u32) -> Result<(), Error> {
	if card.due != i64::from(position) {
		collection.set_new_position(card.card_id, position)?;
	}
	Ok(())
}
