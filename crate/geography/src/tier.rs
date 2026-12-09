extern crate alloc;

use alloc::collections::BTreeMap;

use subject::ItemView;

use crate::order_file::CardKey;

const CARD_TIER_LIST: [CardTier; 4] = [
	CardTier {
		card: "flag_name",
		guard: "picture_1",
		tier: 1,
	},
	CardTier {
		card: "map_name",
		guard: "picture_2",
		tier: 1,
	},
	CardTier {
		card: "capital",
		guard: "capital_list_typed",
		tier: 2,
	},
	CardTier {
		card: "population",
		guard: "population_value",
		tier: 2,
	},
];

struct CardTier {
	card: &'static str,
	guard: &'static str,
	tier: u8,
}

pub(crate) fn card_tier_map(view_list: &[ItemView]) -> BTreeMap<CardKey, u8> {
	view_list
		.iter()
		.flat_map(|view| {
			CARD_TIER_LIST
				.iter()
				.filter(|card_tier| {
					view.field
						.get(card_tier.guard)
						.is_some_and(|value| !value.is_empty())
				})
				.map(|card_tier| {
					let key = CardKey {
						id: view.id.clone(),
						card: card_tier.card.to_owned(),
					};
					(key, card_tier.tier)
				})
		})
		.collect()
}
