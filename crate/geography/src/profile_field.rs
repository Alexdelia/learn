use crate::area;
use crate::currency_text;
use crate::item::Item;
use crate::line_field::line_field;

pub(crate) fn figure_field_list(item: &Item) -> [(&'static str, String); 4] {
	let area = item.area.as_ref();
	let rank = item.world_rank;
	[
		(
			"area",
			area.map_or_default(|found| area::value(found.value)),
		),
		(
			"area_label",
			area.map_or_default(|found| area::label(found.value, found.year)),
		),
		(
			"world_rank_population",
			rank.population.as_ref().map_or_default(ToString::to_string),
		),
		(
			"world_rank_area",
			rank.area.as_ref().map_or_default(ToString::to_string),
		),
	]
}

pub(crate) fn identity_field_list(item: &Item) -> [(&'static str, String); 5] {
	[
		("currency_typed", currency_text::typed(&item.currency_list)),
		(
			"driving",
			item.driving.as_ref().map_or_default(ToString::to_string),
		),
		("script_typed", item.script_list.join(", ")),
		("demonym", item.demonym.clone().unwrap_or_default()),
		(
			"independence",
			item.independence
				.as_ref()
				.map_or_default(ToString::to_string),
		),
	]
}

pub(crate) fn line_field_list(item: &Item) -> [(String, String); 3] {
	[
		(
			"currency".to_owned(),
			line_field(&currency_text::line_list(&item.currency_list)),
		),
		("script".to_owned(), line_field(&item.script_list)),
		("name_local".to_owned(), line_field(&item.name.local_list)),
	]
}
