use anki::{Collection, Model, Template};
use item::SLOT_LIST;
use store::Store;

use crate::card_file::{expand, read};
use crate::error::Error;
use crate::note::FIELD_LIST;

pub(crate) const MODEL_NAME: &str = "learn-chemistry";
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ModelChange {
	Appended,
	Created,
	Same,
	Updated,
}

pub(crate) fn ensure_model(
	collection: &dyn Collection,
	model: &Model,
) -> Result<ModelChange, Error> {
	let Some(field_found) = existing_field_list(collection, &model.name)? else {
		collection.create_model(model)?;
		return Ok(ModelChange::Created);
	};
	let template_found = collection.model_templates(&model.name)?;
	let field_tail = field_tail(&field_found, model)?;
	let template_tail = template_tail(&template_found, model)?;
	if field_tail.is_empty() && template_tail.is_empty() {
		return update_if_changed(collection, model, template_found);
	}
	for field in field_tail {
		collection.add_model_field(&model.name, field)?;
	}
	for template in template_tail {
		collection.add_model_template(&model.name, template)?;
	}
	collection.update_model(model)?;
	Ok(ModelChange::Appended)
}

fn field_tail<'model>(found: &[String], model: &'model Model) -> Result<&'model [String], Error> {
	model
		.field_list
		.strip_prefix(found)
		.ok_or_else(|| Error::FieldMismatch {
			expected: model.field_list.clone(),
			found: found.to_vec(),
		})
}

fn template_tail<'model>(
	found: &[Template],
	model: &'model Model,
) -> Result<&'model [Template], Error> {
	let found_name = name_list(found);
	let expected_name = name_list(&model.template_list);
	if expected_name.starts_with(&found_name) {
		return Ok(model.template_list.get(found.len()..).unwrap_or_default());
	}
	if sorted(&found_name) == sorted(&expected_name) {
		return Ok(&[]);
	}
	Err(Error::TemplateMismatch {
		expected: expected_name,
		found: found_name,
	})
}

fn sorted(name_list: &[String]) -> Vec<String> {
	let mut list = name_list.to_vec();
	list.sort();
	list
}

fn update_if_changed(
	collection: &dyn Collection,
	model: &Model,
	found: Vec<Template>,
) -> Result<ModelChange, Error> {
	if by_name(found) != by_name(model.template_list.clone())
		|| collection.model_styling(&model.name)? != model.css
	{
		collection.update_model(model)?;
		return Ok(ModelChange::Updated);
	}
	Ok(ModelChange::Same)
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
