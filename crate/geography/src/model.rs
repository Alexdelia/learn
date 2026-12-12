use anki::{Model, Template};
use store::Store;
use subject::{Error, SubjectName, expand, read};

use crate::field::field_list;
use crate::picture_slot::MEMORABLE_SLOT_LIST;

pub(crate) const CARD_LIST: [&str; 25] = [
	"flag_name",
	"map_name",
	"capital",
	"population",
	"name_map",
	"outline_name",
	"picture_name_3",
	"picture_name_4",
	"picture_name_5",
	"picture_name_6",
	"alpha_2",
	"alpha_2_name",
	"tld_name",
	"ioc_name",
	"script",
	"capital_name_1",
	"capital_name_2",
	"capital_name_3",
	"language",
	"religion",
	"currency",
	"status",
	"host",
	"host_population",
	"host_area",
];
const SLOTTED_SOURCE_LIST: [SlottedSource; 2] = [
	SlottedSource {
		name: "picture_name",
		slot_list: &MEMORABLE_SLOT_LIST,
	},
	SlottedSource {
		name: "capital_name",
		slot_list: &[1, 2, 3],
	},
];
const CSS_LIST: [&str; 4] = ["style.css", "typed_answer.css", "movement.css", "rank.css"];

struct SlottedSource {
	name: &'static str,
	slot_list: &'static [u8],
}

pub(crate) fn load_model(store: &Store, name: &SubjectName) -> Result<Model, Error> {
	Ok(Model {
		css: CSS_LIST
			.iter()
			.map(|file| read(store, file))
			.collect::<Result<Vec<String>, Error>>()?
			.join("\n"),
		field_list: field_list(),
		name: name.model.to_owned(),
		template_list: CARD_LIST
			.iter()
			.map(|card| load_template(store, card))
			.collect::<Result<_, _>>()?,
	})
}

fn load_template(store: &Store, name: &str) -> Result<Template, Error> {
	let (source, slot) = source_of(name);
	let side = |side: &str| -> Result<String, Error> {
		expand(store, &read(store, &format!("{source}_{side}.html"))?, slot)
	};
	Ok(Template {
		back: side("back")?,
		front: side("front")?,
		name: name.to_owned(),
	})
}

fn source_of(name: &str) -> (&str, Option<u8>) {
	SLOTTED_SOURCE_LIST
		.iter()
		.find_map(|source| {
			source
				.slot_list
				.iter()
				.find(|slot| name == format!("{}_{slot}", source.name))
				.map(|slot| (source.name, Some(*slot)))
		})
		.unwrap_or((name, None))
}
