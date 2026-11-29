use anki::{Collection, Model, Template};
use item::Store;

use crate::error::Error;
use crate::note::FIELD_LIST;

pub(crate) const MODEL_NAME: &str = "learn-chemistry";
const TEMPLATE_LIST: [&str; 3] = ["image", "name", "symbol"];

pub(crate) fn ensure_model(collection: &dyn Collection, model: &Model) -> Result<(), Error> {
	let existing = existing_field_list(collection, &model.name)?;
	let outcome = match existing {
		None => collection.create_model(model),
		Some(found) if found != model.field_list => {
			return Err(Error::FieldMismatch {
				expected: model.field_list.clone(),
				found,
			});
		}
		Some(_) => collection.update_model(model),
	};
	Ok(outcome?)
}

pub(crate) fn load_model(store: &Store) -> Result<Model, Error> {
	Ok(Model {
		css: read(store, "style.css")?,
		field_list: FIELD_LIST.iter().map(|field| (*field).to_owned()).collect(),
		name: MODEL_NAME.to_owned(),
		template_list: TEMPLATE_LIST
			.iter()
			.map(|name| load_template(store, name))
			.collect::<Result<_, _>>()?,
	})
}

fn load_template(store: &Store, name: &str) -> Result<Template, Error> {
	Ok(Template {
		back: read(store, &format!("{name}_back.html"))?,
		front: read(store, &format!("{name}_front.html"))?,
		name: name.to_owned(),
	})
}

fn read(store: &Store, file: &str) -> Result<String, Error> {
	let path = format!("card/{file}");
	let bytes = store
		.read(&path)?
		.ok_or_else(|| Error::MissingFile(path.clone()))?;
	String::from_utf8(bytes).map_err(|_error| Error::Item {
		id: path,
		message: "not valid UTF-8".to_owned(),
	})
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
