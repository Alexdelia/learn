use store::Store;
use subject::{CardOrder, Error, ItemView};

use crate::load_rank::load_rank;
use crate::order::{OrderEntry, positions};
use crate::view_kind::view_kind;

pub(crate) fn note_order(store: &Store, view_list: &[ItemView]) -> Result<CardOrder, Error> {
	let rank = load_rank(store)?;
	let entry_list: Vec<OrderEntry<'_>> = view_list
		.iter()
		.map(|view| {
			let kind = view_kind(view);
			OrderEntry {
				id: &view.id,
				kind,
				rank: rank
					.as_ref()
					.and_then(|file| file.get(&view.id))
					.map(|ranked| ranked.rank),
				total: rank.as_ref().map_or(0, |file| file.total(kind)),
			}
		})
		.collect();
	Ok(CardOrder::ByNote(positions(&entry_list)))
}
