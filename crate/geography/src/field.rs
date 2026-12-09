extern crate alloc;

use alloc::collections::BTreeMap;

use html_text::html_from_text;
use item::{SLOT_LIST, picture_field_pair};

use crate::badge::badge;
use crate::capital_text;
use crate::claim_text;
use crate::item::Item;
use crate::population;
use crate::recognition_text;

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
		.collect()
}

#[must_use]
pub fn field_map(model: &str, item: &Item) -> BTreeMap<String, String> {
	let mut map: BTreeMap<String, String> = text_field_list(item)
		.into_iter()
		.map(|(name, text)| (name.to_owned(), html_from_text(&text)))
		.collect();
	map.extend(name_field_list(item));
	map.extend(source_field_list(item));
	map.extend(
		population_field_list(item)
			.into_iter()
			.map(|(name, text)| (name.to_owned(), text)),
	);
	for slot in SLOT_LIST {
		map.extend(picture_field_list(model, item, slot));
	}
	map
}

fn text_field_list(item: &Item) -> [(&'static str, String); 10] {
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
		("hook", item.hook.clone().unwrap_or_default()),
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

fn line_field(text_list: &[String]) -> String {
	text_list
		.iter()
		.map(|text| html_from_text(text))
		.collect::<Vec<String>>()
		.join("\n")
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

fn source_field_list(item: &Item) -> [(String, String); 2] {
	[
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

fn picture_field_list(model: &str, item: &Item, slot: u8) -> [(String, String); 3] {
	let picture = item.picture_list.iter().find(|found| found.slot == slot);
	let [image, kind] = picture_field_pair(model, &item.id, slot, picture);
	[
		image,
		kind,
		(
			format!("caption_{slot}"),
			picture.map_or_default(|found| html_from_text(&found.caption)),
		),
	]
}
