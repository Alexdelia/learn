use anki::{Error, Model, NoteInfo, Template};

use crate::state::State;
use crate::state::card::attach_cards;

pub(crate) fn add_field(state: &mut State, model: &str, field: &str) -> Result<(), Error> {
	let stored = state.model_map.get_mut(model).ok_or_else(not_found)?;
	if stored.field_list.iter().any(|existing| existing == field) {
		return Err(Error::Anki(format!("field already exists: {field}")));
	}
	stored.field_list.push(field.to_owned());
	state.sync_gate.schema_changed = true;
	for info in state
		.note_map
		.values_mut()
		.filter(|info| info.model_name == model)
	{
		info.field.extend([(field.to_owned(), String::new())]);
	}
	Ok(())
}

pub(crate) fn add_template(
	state: &mut State,
	model: &str,
	template: &Template,
) -> Result<(), Error> {
	let stored = state.model_map.get_mut(model).ok_or_else(not_found)?;
	if stored
		.template_list
		.iter()
		.any(|existing| existing.name == template.name)
	{
		return Err(Error::Anki(format!(
			"template already exists: {}",
			template.name
		)));
	}
	stored.template_list.push(template.clone());
	state.sync_gate.schema_changed = true;
	let mut note_list: Vec<NoteInfo> = state
		.note_map
		.values()
		.filter(|info| info.model_name == model)
		.cloned()
		.collect();
	for info in &mut note_list {
		attach_cards(state, info);
	}
	state
		.note_map
		.extend(note_list.into_iter().map(|info| (info.note_id, info)));
	Ok(())
}

pub(crate) fn create_model(state: &mut State, model: &Model) -> Result<(), Error> {
	if state.model_map.contains_key(&model.name) {
		return Err(Error::Anki("Model name already exists".to_owned()));
	}
	state
		.model_map
		.extend([(model.name.clone(), model.clone())]);
	Ok(())
}

pub(crate) fn model_of<'state>(state: &'state State, name: &str) -> Result<&'state Model, Error> {
	state.model_map.get(name).ok_or_else(not_found)
}

fn not_found() -> Error {
	Error::Anki("model was not found".to_owned())
}

pub(crate) fn update_model(state: &mut State, model: &Model) -> Result<(), Error> {
	let stored = state.model_map.get_mut(&model.name).ok_or_else(not_found)?;
	if let Some(unknown) = model.template_list.iter().find(|template| {
		!stored
			.template_list
			.iter()
			.any(|existing| existing.name == template.name)
	}) {
		return Err(Error::Anki(format!(
			"template was not found: {}",
			unknown.name
		)));
	}
	stored.css.clone_from(&model.css);
	for template in &mut stored.template_list {
		if let Some(update) = model
			.template_list
			.iter()
			.find(|update| update.name == template.name)
		{
			template.front.clone_from(&update.front);
			template.back.clone_from(&update.back);
		}
	}
	state.update_model_count = state.update_model_count.saturating_add(1);
	Ok(())
}
