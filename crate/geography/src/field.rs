extern crate alloc;

use alloc::collections::BTreeMap;

use html_text::html_from_text;
use item::SLOT_LIST;

use crate::badge::badge;
use crate::capital_text;
use crate::claim_text;
use crate::code_cue;
use crate::code_text;
use crate::item::Item;
use crate::language_text;
use crate::line_field::line_field;
use crate::movement_field::movement_field_list;
use crate::outline_field::{OUTLINE_FIELD, outline_field};
use crate::picture_field::{DESCRIPTION_FIELD_PREFIX, picture_field_list};
use crate::population;
use crate::profile_field::{figure_field_list, identity_field_list, line_field_list};
use crate::recognition_text;
use crate::religion_text;
use crate::source_field::source_field_list;
use crate::status_text;

const BASE_FIELD_LIST: [&str; 14] = [
	"id",
	"kind",
	"name",
	"name_variant",
	"name_long",
	"badge",
	"recognition",
	"claim",
	"capital",
	"capital_list_typed",
	"population",
	"population_value",
	"population_label",
	"hook",
];
const PICTURE_FIELD_PREFIX_LIST: [&str; 3] = ["picture", "picture_kind", "caption"];
const SOURCE_FIELD_LIST: [&str; 2] = ["population_source", "recognition_source"];
const NAME_TAIL_FIELD_LIST: [&str; 2] = ["name_former", "name_accepted"];
const PROFILE_FIELD_LIST: [&str; 20] = [
	"area",
	"area_label",
	"world_rank_population",
	"world_rank_area",
	"alpha_2",
	"alpha_3",
	"tld",
	"ioc",
	"phone",
	"vehicle",
	"code_source",
	"currency",
	"currency_typed",
	"driving",
	"script",
	"script_typed",
	"demonym",
	"independence",
	"name_local",
	"area_source",
];
const LANGUAGE_RELIGION_FIELD_LIST: [&str; 6] = [
	"language",
	"language_typed",
	"religion",
	"religion_typed",
	"language_source",
	"religion_source",
];

const MOVEMENT_FIELD_LIST: [&str; 11] = [
	"host_typed",
	"host_population",
	"host_area",
	"host_share",
	"referendum",
	"conflict",
	"government",
	"host_share_source",
	"referendum_source",
	"conflict_source",
	"government_source",
];
const RANK_FIELD: &str = "rank";
const CUE_FIELD_LIST: [&str; 2] = ["tld_cue", "ioc_cue"];
const STATUS_FIELD: &str = "status_typed";

#[must_use]
pub fn field_list() -> Vec<String> {
	BASE_FIELD_LIST
		.into_iter()
		.map(str::to_owned)
		.chain(PICTURE_FIELD_PREFIX_LIST.into_iter().flat_map(|prefix| {
			SLOT_LIST
				.into_iter()
				.map(move |slot| format!("{prefix}_{slot}"))
		}))
		.chain(SOURCE_FIELD_LIST.into_iter().map(str::to_owned))
		.chain(NAME_TAIL_FIELD_LIST.into_iter().map(str::to_owned))
		.chain(
			SLOT_LIST
				.into_iter()
				.map(|slot| format!("{DESCRIPTION_FIELD_PREFIX}_{slot}")),
		)
		.chain(PROFILE_FIELD_LIST.into_iter().map(str::to_owned))
		.chain(LANGUAGE_RELIGION_FIELD_LIST.into_iter().map(str::to_owned))
		.chain(MOVEMENT_FIELD_LIST.into_iter().map(str::to_owned))
		.chain([OUTLINE_FIELD.to_owned(), RANK_FIELD.to_owned()])
		.chain(CUE_FIELD_LIST.into_iter().map(str::to_owned))
		.chain(capital_text::CITY_FIELD_LIST.into_iter().map(str::to_owned))
		.chain([STATUS_FIELD.to_owned()])
		.collect()
}

#[must_use]
pub fn field_map(model: &str, item: &Item, fame: &str) -> BTreeMap<String, String> {
	let mut map: BTreeMap<String, String> = text_field_list(item)
		.into_iter()
		.chain(figure_field_list(item))
		.chain(code_text::field_list(item.code.as_ref()))
		.chain(code_cue::field_list(item.code.as_ref()))
		.chain(identity_field_list(item))
		.map(|(name, text)| (name.to_owned(), html_from_text(&text)))
		.chain(
			capital_text::city_field_list(&item.capital_list)
				.into_iter()
				.map(|(name, text)| (name, html_from_text(&text))),
		)
		.collect();
	map.extend(name_field_list(item));
	map.extend(line_field_list(item));
	map.extend(source_field_list(item));
	map.extend(movement_field_list(item));
	map.extend(
		language_text::field_list(&item.language)
			.into_iter()
			.chain(religion_text::field_list(&item.religion_list))
			.map(|(name, text)| (name.to_owned(), text)),
	);
	map.extend(
		population_field_list(item)
			.into_iter()
			.map(|(name, text)| (name.to_owned(), text)),
	);
	for slot in SLOT_LIST {
		map.extend(picture_field_list(model, item, slot));
	}
	map.extend([
		(OUTLINE_FIELD.to_owned(), outline_field(model, item)),
		(RANK_FIELD.to_owned(), fame.to_owned()),
	]);
	map
}

fn text_field_list(item: &Item) -> [(&'static str, String); 11] {
	[
		("id", item.id.clone()),
		("kind", item.kind.to_string()),
		("name", item.name.official.clone()),
		("name_long", item.name.long.clone().unwrap_or_default()),
		("badge", badge(item)),
		(
			"recognition",
			item.recognition
				.as_ref()
				.map_or_default(recognition_text::section),
		),
		("claim", claim_text::line_list(&item.claim_list)),
		("capital", capital_text::line_list(&item.capital_list)),
		(
			"capital_list_typed",
			capital_text::typed(&item.capital_list),
		),
		("hook", String::new()),
		(
			STATUS_FIELD,
			status_text::typed(item.controller.as_deref(), &item.claim_list),
		),
	]
}

fn name_field_list(item: &Item) -> [(String, String); 3] {
	let variant = &item.name.variant_list;
	let former = &item.name.former_list;
	[
		("name_variant".to_owned(), line_field(variant)),
		("name_former".to_owned(), line_field(former)),
		(
			"name_accepted".to_owned(),
			line_field(&[variant.as_slice(), former.as_slice()].concat()),
		),
	]
}

fn population_field_list(item: &Item) -> [(&'static str, String); 3] {
	let dated = item.population.as_ref();
	[
		(
			"population",
			dated.map_or_default(|found| population::exact(found.value)),
		),
		(
			"population_label",
			dated.map_or_default(|found| population::label(found.value, found.year)),
		),
		(
			"population_value",
			dated.map_or_default(|found| found.value.to_string()),
		),
	]
}
