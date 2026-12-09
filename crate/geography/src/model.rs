use anki::{Model, Template};
use store::Store;
use subject::{Error, SubjectName, expand, read};

use crate::field::field_list;

pub(crate) const CARD_LIST: [&str; 4] = ["flag_name", "map_name", "capital", "population"];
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
	let side = |side: &str| -> Result<String, Error> {
		expand(store, &read(store, &format!("{name}_{side}.html"))?, None)
	};
	Ok(Template {
		back: side("back")?,
		front: side("front")?,
		name: name.to_owned(),
	})
}
