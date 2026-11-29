extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use transport::Transport;

use crate::card::{CardInfo, Review};
use crate::collection::Collection;
use crate::envelope::{call, call_unit};
use crate::error::Error;
use crate::model::{Model, Template};
use crate::note::{NewNote, NoteInfo};
use crate::wire::{WireCard, WireNote, WireReview, WireStyling, WireTemplate};

#[derive(Clone, Copy)]
pub struct Client<'transport> {
	transport: &'transport dyn Transport,
}

impl<'transport> Client<'transport> {
	#[must_use]
	pub fn new(transport: &'transport dyn Transport) -> Self {
		Self { transport }
	}
}

impl fmt::Debug for Client<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Client").finish_non_exhaustive()
	}
}

impl Collection for Client<'_> {
	fn add_note(&self, note: &NewNote) -> Result<u64, Error> {
		let params = json!({"note": {
			"deckName": note.deck,
			"modelName": note.model,
			"fields": note.field,
			"tags": note.tag_list,
		}});
		call(self.transport, "addNote", &params)
	}

	fn add_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error> {
		reject_bad_tag(tag)?;
		let params = json!({"notes": note_list, "tags": tag});
		call_unit(self.transport, "addTags", &params)
	}

	fn cards_info(&self, card_list: &[u64]) -> Result<Vec<CardInfo>, Error> {
		let params = json!({"cards": card_list});
		let wire_list: Vec<WireCard> = call(self.transport, "cardsInfo", &params)?;
		Ok(wire_list.into_iter().map(CardInfo::from).collect())
	}

	fn create_deck(&self, name: &str) -> Result<(), Error> {
		call_unit(self.transport, "createDeck", &json!({"deck": name}))
	}

	fn create_model(&self, model: &Model) -> Result<(), Error> {
		let params = json!({
			"modelName": model.name,
			"inOrderFields": model.field_list,
			"css": model.css,
			"isCloze": false,
			"cardTemplates": template_list(model),
		});
		call_unit(self.transport, "createModel", &params)
	}

	fn find_notes(&self, query: &str) -> Result<Vec<u64>, Error> {
		call(self.transport, "findNotes", &json!({"query": query}))
	}

	fn model_field_names(&self, model: &str) -> Result<Vec<String>, Error> {
		call(
			self.transport,
			"modelFieldNames",
			&json!({"modelName": model}),
		)
	}

	fn model_names(&self) -> Result<Vec<String>, Error> {
		call(self.transport, "modelNames", &json!({}))
	}

	fn model_styling(&self, model: &str) -> Result<String, Error> {
		let styling: WireStyling =
			call(self.transport, "modelStyling", &json!({"modelName": model}))?;
		Ok(styling.css)
	}

	fn model_templates(&self, model: &str) -> Result<Vec<Template>, Error> {
		let wire_map: BTreeMap<String, WireTemplate> = call(
			self.transport,
			"modelTemplates",
			&json!({"modelName": model}),
		)?;
		Ok(wire_map
			.into_iter()
			.map(|(name, wire)| wire.into_template(name))
			.collect())
	}

	fn notes_info(&self, note_list: &[u64]) -> Result<Vec<NoteInfo>, Error> {
		let params = json!({"notes": note_list});
		let wire_list: Vec<WireNote> = call(self.transport, "notesInfo", &params)?;
		Ok(wire_list.into_iter().map(NoteInfo::from).collect())
	}

	fn remove_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error> {
		reject_bad_tag(tag)?;
		let params = json!({"notes": note_list, "tags": tag});
		call_unit(self.transport, "removeTags", &params)
	}

	fn retrieve_media_file(&self, name: &str) -> Result<Option<Vec<u8>>, Error> {
		let params = json!({"filename": name});
		let reply: Value = call(self.transport, "retrieveMediaFile", &params)?;
		match reply {
			Value::String(encoded) => STANDARD
				.decode(encoded)
				.map(Some)
				.map_err(|error| Error::decode(&error)),
			Value::Bool(false) => Ok(None),
			other @ (Value::Null
			| Value::Bool(true)
			| Value::Number(_)
			| Value::Array(_)
			| Value::Object(_)) => Err(Error::decode(&format!("unexpected media reply {other}"))),
		}
	}

	fn reviews_of_cards(&self, card_list: &[u64]) -> Result<BTreeMap<u64, Vec<Review>>, Error> {
		let params = json!({"cards": card_list});
		let wire_map: BTreeMap<String, Vec<WireReview>> =
			call(self.transport, "getReviewsOfCards", &params)?;
		wire_map
			.into_iter()
			.map(|(key, wire_list)| {
				let card = key.parse().map_err(|error| Error::decode(&error))?;
				Ok((card, wire_list.into_iter().map(Review::from).collect()))
			})
			.collect()
	}

	fn set_new_position(&self, card: u64, position: u32) -> Result<(), Error> {
		let params = json!({
			"card": card,
			"keys": ["due"],
			"newValues": [position],
			"warning_check": true,
		});
		let reply: Value = call(self.transport, "setSpecificValueOfCard", &params)?;
		if is_all_true(&reply) {
			Ok(())
		} else {
			Err(Error::Anki(format!("card {card}: position was not set")))
		}
	}

	fn store_media_file(&self, name: &str, bytes: &[u8]) -> Result<(), Error> {
		let params = json!({"filename": name, "data": STANDARD.encode(bytes)});
		call_unit(self.transport, "storeMediaFile", &params)
	}

	fn sync(&self) -> Result<(), Error> {
		call_unit(self.transport, "sync", &json!({})).map_err(Error::of_sync)
	}

	fn update_model(&self, model: &Model) -> Result<(), Error> {
		let templates = json!({"model": {"name": model.name, "templates": template_map(model)}});
		call_unit(self.transport, "updateModelTemplates", &templates)?;
		let styling = json!({"model": {"name": model.name, "css": model.css}});
		call_unit(self.transport, "updateModelStyling", &styling)
	}

	fn update_note_fields(&self, note: u64, field: &BTreeMap<String, String>) -> Result<(), Error> {
		let params = json!({"note": {"id": note, "fields": field}});
		call_unit(self.transport, "updateNoteFields", &params)
	}
}

fn is_all_true(reply: &Value) -> bool {
	reply
		.as_array()
		.is_some_and(|list| list.iter().all(|item| item.as_bool() == Some(true)))
}

fn reject_bad_tag(tag: &str) -> Result<(), Error> {
	if tag.is_empty() || tag.contains(char::is_whitespace) {
		return Err(Error::Anki(format!(
			"tag {tag:?} is empty or contains whitespace"
		)));
	}
	Ok(())
}

fn template_list(model: &Model) -> Value {
	model
		.template_list
		.iter()
		.map(
			|template| json!({"Name": template.name, "Front": template.front, "Back": template.back}),
		)
		.collect()
}

fn template_map(model: &Model) -> Value {
	model
		.template_list
		.iter()
		.map(|template| {
			(
				template.name.clone(),
				json!({"Front": template.front, "Back": template.back}),
			)
		})
		.collect()
}
