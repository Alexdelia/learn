use anki::{Collection, Model, Template};
use item::{SLOT_LIST, Store};

use crate::card_file::{expand, read};
use crate::error::Error;
use crate::note::FIELD_LIST;

pub(crate) const MODEL_NAME: &str = "learn-chemistry";
pub(crate) const CARD_LIST: [&str; 9] = [
	"fact",
	"picture_1",
	"picture_2",
	"picture_3",
	"picture_4",
	"picture_5",
	"picture_6",
	"table",
	"symbol",
];
const CSS_LIST: [&str; 3] = ["style.css", "head.css", "table.css"];
const PICTURE_SOURCE: &str = "picture";

pub(crate) fn ensure_model(collection: &dyn Collection, model: &Model) -> Result<(), Error> {
	match existing_field_list(collection, &model.name)? {
		None => Ok(collection.create_model(model)?),
		Some(found) if found != model.field_list => Err(Error::FieldMismatch {
			expected: model.field_list.clone(),
			found,
		}),
		Some(_) => update_if_changed(collection, model),
	}
}

fn update_if_changed(collection: &dyn Collection, model: &Model) -> Result<(), Error> {
	let found = by_name(collection.model_templates(&model.name)?);
	let expected = by_name(model.template_list.clone());
	if name_list(&found) != name_list(&expected) {
		return Err(Error::TemplateMismatch {
			expected: name_list(&model.template_list),
			found: name_list(&found),
		});
	}
	if found != expected || collection.model_styling(&model.name)? != model.css {
		collection.update_model(model)?;
	}
	Ok(())
}

fn by_name(mut template_list: Vec<Template>) -> Vec<Template> {
	template_list.sort_by(|left, right| left.name.cmp(&right.name));
	template_list
}

fn name_list(template_list: &[Template]) -> Vec<String> {
	template_list
		.iter()
		.map(|template| template.name.clone())
		.collect()
}

pub(crate) fn load_model(store: &Store) -> Result<Model, Error> {
	Ok(Model {
		css: CSS_LIST
			.iter()
			.map(|file| read(store, file))
			.collect::<Result<Vec<String>, Error>>()?
			.join("\n"),
		field_list: FIELD_LIST.iter().map(|field| (*field).to_owned()).collect(),
		name: MODEL_NAME.to_owned(),
		template_list: CARD_LIST
			.iter()
			.map(|name| load_template(store, name))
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

fn existing_field_list(
	collection: &dyn Collection,
	name: &str,
) -> Result<Option<Vec<String>>, anki::Error> {
	collection
		.model_names()?
		.iter()
		.any(|existing| existing == name)
		.then(|| collection.model_field_names(name))
		.transpose()
}
