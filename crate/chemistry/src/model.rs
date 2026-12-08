use anki::{Model, Template};
use item::SLOT_LIST;
use store::Store;
use subject::{Error, SubjectName, expand, read};

use crate::note::FIELD_LIST;

pub(crate) const CARD_LIST: [&str; 11] = [
	"fact",
	"picture_1",
	"picture_2",
	"picture_3",
	"picture_4",
	"picture_5",
	"picture_6",
	"table",
	"symbol",
	"name",
	"number",
];
const CSS_LIST: [&str; 4] = ["style.css", "head.css", "table.css", "type.css"];
const PICTURE_SOURCE: &str = "picture";

pub(crate) fn load_model(store: &Store, name: &SubjectName) -> Result<Model, Error> {
	Ok(Model {
		css: CSS_LIST
			.iter()
			.map(|file| read(store, file))
			.collect::<Result<Vec<String>, Error>>()?
			.join("\n"),
		field_list: FIELD_LIST.iter().map(|field| (*field).to_owned()).collect(),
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
	SLOT_LIST
		.into_iter()
		.find(|slot| name == format!("{PICTURE_SOURCE}_{slot}"))
		.map_or((name, None), |slot| (PICTURE_SOURCE, Some(slot)))
}
