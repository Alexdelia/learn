use anki::{Model, Template};
use store::Store;
use subject::{Error, SubjectName, expand, read};

use crate::field::field_list;

pub(crate) const CARD_LIST: [&str; 15] = [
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
];
const PICTURE_NAME_SLOT_LIST: [u8; 4] = [3, 4, 5, 6];
const PICTURE_NAME_SOURCE: &str = "picture_name";
const CSS_LIST: [&str; 3] = ["style.css", "movement.css", "rank.css"];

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
	PICTURE_NAME_SLOT_LIST
		.into_iter()
		.find(|slot| name == format!("{PICTURE_NAME_SOURCE}_{slot}"))
		.map_or((name, None), |slot| (PICTURE_NAME_SOURCE, Some(slot)))
}
