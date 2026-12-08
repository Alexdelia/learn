extern crate alloc;

use alloc::collections::BTreeMap;

use anki::Collection;
use rank::RankFile;

use crate::error::Error;
use crate::load::Loaded;
use crate::order::{OrderEntry, positions};
use crate::progress_step::Outcome;
use crate::view_kind::view_kind;

pub(crate) fn order_new_card(
	collection: &dyn Collection,
	rank: Option<&RankFile>,
	loaded_list: &[Loaded],
	outcome_map: &BTreeMap<String, Outcome>,
) -> Result<(), Error> {
	let entry_list: Vec<OrderEntry<'_>> = loaded_list
		.iter()
		.map(|loaded| {
			let kind = view_kind(&loaded.view);
			OrderEntry {
				id: &loaded.view.id,
				kind,
				rank: rank
					.and_then(|file| file.get(&loaded.view.id))
					.map(|ranked| ranked.rank),
				total: rank.map_or(0, |file| file.total(kind)),
			}
		})
		.collect();
	let position_map = positions(&entry_list);
	for (id, outcome) in outcome_map {
		let position = position_map.get(id).copied().unwrap_or_default();
		for card in outcome
			.card_list
			.iter()
			.filter(|card| card.new && card.due != i64::from(position))
		{
			collection.set_new_position(card.card_id, position)?;
		}
	}
	Ok(())
}
