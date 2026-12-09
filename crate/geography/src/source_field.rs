use html_text::html_from_text;

use crate::item::Item;

pub(crate) fn source_field_list(item: &Item) -> [(String, String); 3] {
	[
		(
			"area_source".to_owned(),
			item.area
				.as_ref()
				.map_or_default(|found| html_from_text(&found.source)),
		),
		(
			"population_source".to_owned(),
			item.population
				.as_ref()
				.map_or_default(|found| html_from_text(&found.source)),
		),
		(
			"recognition_source".to_owned(),
			item.recognition
				.as_ref()
				.map_or_default(|found| html_from_text(&found.count.source)),
		),
	]
}
