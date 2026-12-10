const ALIAS_LIST: [Alias; 2] = [
	Alias {
		natural_earth: "KOS",
		wikidata: "XKS",
		world_bank: "XKX",
	},
	Alias {
		natural_earth: "PSX",
		wikidata: "PSE",
		world_bank: "PSE",
	},
];

struct Alias {
	natural_earth: &'static str,
	wikidata: &'static str,
	world_bank: &'static str,
}

pub(crate) fn world_bank_alpha_3(wikidata_alpha_3: &str) -> &str {
	ALIAS_LIST
		.iter()
		.find(|alias| alias.wikidata == wikidata_alpha_3)
		.map_or(wikidata_alpha_3, |alias| alias.world_bank)
}

pub(crate) fn wikidata_alpha_3(natural_earth_alpha_3: &str) -> &str {
	ALIAS_LIST
		.iter()
		.find(|alias| alias.natural_earth == natural_earth_alpha_3)
		.map_or(natural_earth_alpha_3, |alias| alias.wikidata)
}
