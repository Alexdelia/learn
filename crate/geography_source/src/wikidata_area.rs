use crate::decimal::scaled;
use crate::wikidata_group::Group;
use crate::wikidata_year::wikidata_year;

const SQUARE_METRE_TO_TENTH_KILOMETRE: i8 = -5;

pub(crate) struct AreaPick {
	pub tenth: Option<u64>,
	pub year: Option<u16>,
}

pub(crate) fn area_pick(group: &Group<'_>) -> AreaPick {
	let tenth = group
		.all("area")
		.iter()
		.filter_map(|text| tenth_of(text))
		.max();
	let year = group
		.pair_list("areaTime", "area")
		.into_iter()
		.filter(|&(_time, text)| tenth.is_some() && tenth_of(text) == tenth)
		.filter_map(|(time, _text)| wikidata_year(time))
		.max();
	AreaPick { tenth, year }
}

fn tenth_of(text: &str) -> Option<u64> {
	scaled(text, SQUARE_METRE_TO_TENTH_KILOMETRE)
}
