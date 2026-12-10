extern crate alloc;

use alloc::collections::BTreeMap;

use subject::ItemView;

use crate::order_file::CardKey;

const CARD_TIER_LIST: [CardTier; 25] = [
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
	CardTier {
		card: "name_map",
		guard: "picture_2",
		tier: 1,
	},
	CardTier {
		card: "outline_name",
		guard: "outline",
		tier: 1,
	},
	CardTier {
		card: "picture_name_3",
		guard: "picture_3",
		tier: 3,
	},
	CardTier {
		card: "picture_name_4",
		guard: "picture_4",
		tier: 3,
	},
	CardTier {
		card: "picture_name_5",
		guard: "picture_5",
		tier: 3,
	},
	CardTier {
		card: "picture_name_6",
		guard: "picture_6",
		tier: 3,
	},
	CardTier {
		card: "alpha_2",
		guard: "alpha_2",
		tier: 3,
	},
	CardTier {
		card: "alpha_2_name",
		guard: "alpha_2",
		tier: 3,
	},
	CardTier {
		card: "tld_name",
		guard: "tld_cue",
		tier: 3,
	},
	CardTier {
		card: "ioc_name",
		guard: "ioc_cue",
		tier: 3,
	},
	CardTier {
		card: "script",
		guard: "script_typed",
		tier: 3,
	},
	CardTier {
		card: "capital_name_1",
		guard: "capital_city_1",
		tier: 2,
	},
	CardTier {
		card: "capital_name_2",
		guard: "capital_city_2",
		tier: 2,
	},
	CardTier {
		card: "capital_name_3",
		guard: "capital_city_3",
		tier: 2,
	},
	CardTier {
		card: "language",
		guard: "language_typed",
		tier: 2,
	},
	CardTier {
		card: "religion",
		guard: "religion_typed",
		tier: 2,
	},
	CardTier {
		card: "currency",
		guard: "currency_typed",
		tier: 2,
	},
	CardTier {
		card: "status",
		guard: "status_typed",
		tier: 2,
	},
	CardTier {
		card: "host",
		guard: "host_typed",
		tier: 2,
	},
	CardTier {
		card: "host_population",
		guard: "host_population",
		tier: 2,
	},
	CardTier {
		card: "host_area",
		guard: "host_area",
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
