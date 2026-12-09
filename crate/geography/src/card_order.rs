use store::Store;
use subject::{CardOrder, Error, ItemView};

use crate::host_map::host_map;
use crate::order::order;
use crate::order_file::{ORDER_FILE, read, render};

const ORDER_SEED: u64 = 0x6765_6f67_7261_7068;

pub(crate) fn card_order(store: &Store, view_list: &[ItemView]) -> Result<CardOrder, Error> {
	let saved = read(store)?;
	let ordered = order(&saved, view_list, &host_map(view_list)?, ORDER_SEED);
	if ordered != saved {
		store.write(ORDER_FILE, render(&ordered)?.as_bytes())?;
	}
	Ok(CardOrder::ByCard(
		ordered
			.position_map
			.into_iter()
			.map(|(key, position)| ((key.id, key.card), position))
			.collect(),
	))
}
