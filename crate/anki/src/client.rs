extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::account::Account;
use crate::card::{CardInfo, Review};
use crate::channel::Channel;
use crate::collection::Collection;
use crate::envelope::{call, call_unit};
use crate::error::Error;
use crate::flag::Flag;
use crate::fsrs_fit::FsrsFit;
use crate::model::{Model, Template};
use crate::note::{NewNote, NoteInfo};
use crate::setting::{SettingMap, SettingRead};
use crate::wire::{WireCard, WireFit, WireNote, WireReview, WireStyling, WireTemplateList};

#[derive(Clone, Copy)]
pub struct Client<'channel> {
	channel: &'channel dyn Channel,
}

impl<'channel> Client<'channel> {
	pub(crate) const fn channel(&self) -> &'channel dyn Channel {
		self.channel
	}

	#[must_use]
	pub fn new(channel: &'channel dyn Channel) -> Self {
		Self { channel }
	}
}

impl fmt::Debug for Client<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Client").finish_non_exhaustive()
	}
}

impl Account for Client<'_> {
	fn login(&self, username: &str, password: &str) -> Result<(), Error> {
		let params = json!({"username": username, "password": password});
		call_unit(self.channel, "login", &params)
	}
}

impl Collection for Client<'_> {
	fn add_model_field(&self, model: &str, field: &str) -> Result<(), Error> {
		let params = json!({"modelName": model, "fieldName": field});
		call_unit(self.channel, "modelFieldAdd", &params)
	}

	fn add_model_template(&self, model: &str, template: &Template) -> Result<(), Error> {
		let params = json!({
			"modelName": model,
			"template": {"Name": template.name, "Front": template.front, "Back": template.back},
		});
		call_unit(self.channel, "modelTemplateAdd", &params)
	}

	fn add_note(&self, note: &NewNote) -> Result<u64, Error> {
		let params = json!({"note": {
			"deckName": note.deck,
			"modelName": note.model,
			"fields": note.field,
			"tags": note.tag_list,
		}});
		call(self.channel, "addNote", &params)
	}

	fn add_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error> {
		reject_bad_tag(tag)?;
		let params = json!({"notes": note_list, "tags": tag});
		call_unit(self.channel, "addTags", &params)
	}

	fn cards_info(&self, card_list: &[u64]) -> Result<Vec<CardInfo>, Error> {
		let params = json!({"cards": card_list});
		let wire_list: Vec<WireCard> = call(self.channel, "cardsInfo", &params)?;
		Ok(wire_list.into_iter().map(CardInfo::from).collect())
	}

	fn create_deck(&self, name: &str) -> Result<(), Error> {
		call_unit(self.channel, "createDeck", &json!({"deck": name}))
	}

	fn create_model(&self, model: &Model) -> Result<(), Error> {
		let params = json!({
			"modelName": model.name,
			"inOrderFields": model.field_list,
			"css": model.css,
			"isCloze": false,
			"cardTemplates": template_list(model),
		});
		call_unit(self.channel, "createModel", &params)
	}

	fn delete_notes(&self, note_list: &[u64]) -> Result<(), Error> {
		call_unit(self.channel, "deleteNotes", &json!({"notes": note_list}))
	}

	fn find_notes(&self, query: &str) -> Result<Vec<u64>, Error> {
		call(self.channel, "findNotes", &json!({"query": query}))
	}

	fn has_unsynced_schema_change(&self) -> Result<bool, Error> {
		call(self.channel, "schemaChanged", &json!({}))
	}

	fn model_field_names(&self, model: &str) -> Result<Vec<String>, Error> {
		call(
			self.channel,
			"modelFieldNames",
			&json!({"modelName": model}),
		)
	}

	fn model_names(&self) -> Result<Vec<String>, Error> {
		call(self.channel, "modelNames", &json!({}))
	}

	fn model_styling(&self, model: &str) -> Result<String, Error> {
		let styling: WireStyling =
			call(self.channel, "modelStyling", &json!({"modelName": model}))?;
		Ok(styling.css)
	}

	fn model_templates(&self, model: &str) -> Result<Vec<Template>, Error> {
		let wire_list: WireTemplateList =
			call(self.channel, "modelTemplates", &json!({"modelName": model}))?;
		Ok(wire_list
			.0
			.into_iter()
			.map(|(name, wire)| wire.into_template(name))
			.collect())
	}

	fn notes_info(&self, note_list: &[u64]) -> Result<Vec<NoteInfo>, Error> {
		let params = json!({"notes": note_list});
		let wire_list: Vec<WireNote> = call(self.channel, "notesInfo", &params)?;
		Ok(wire_list.into_iter().map(NoteInfo::from).collect())
	}

	fn optimize_fsrs(&self, deck: &str) -> Result<FsrsFit, Error> {
		let fit: WireFit = call(self.channel, "optimizeFsrs", &json!({"deck": deck}))?;
		Ok(FsrsFit::from(fit))
	}

	fn remove_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error> {
		reject_bad_tag(tag)?;
		let params = json!({"notes": note_list, "tags": tag});
		call_unit(self.channel, "removeTags", &params)
	}

	fn retrieve_media_file(&self, name: &str) -> Result<Option<Vec<u8>>, Error> {
		let params = json!({"filename": name});
		let reply: Value = call(self.channel, "retrieveMediaFile", &params)?;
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
			call(self.channel, "getReviewsOfCards", &params)?;
		wire_map
			.into_iter()
			.map(|(key, wire_list)| {
				let card = key.parse().map_err(|error| Error::decode(&error))?;
				Ok((card, wire_list.into_iter().map(Review::from).collect()))
			})
			.collect()
	}

	fn set_card_flag(&self, card: u64, flag: Option<Flag>) -> Result<(), Error> {
		let params = json!({"cards": [card], "flag": flag.map_or(0, Flag::number)});
		call_unit(self.channel, "setCardFlag", &params)
	}

	fn set_new_position(&self, card: u64, position: u32) -> Result<(), Error> {
		let params = json!({
			"card": card,
			"keys": ["due"],
			"newValues": [position],
			"warning_check": true,
		});
		let reply: Value = call(self.channel, "setSpecificValueOfCard", &params)?;
		if is_all_true(&reply) {
			Ok(())
		} else {
			Err(Error::Anki(format!("card {card}: position was not set")))
		}
	}

	fn set_settings(&self, deck_list: &[&str], setting: &SettingMap) -> Result<(), Error> {
		let params = json!({"deckList": deck_list, "settings": setting});
		call_unit(self.channel, "setSettings", &params)
	}

	fn settings(&self, deck_list: &[&str]) -> Result<SettingRead, Error> {
		call(self.channel, "getSettings", &json!({"deckList": deck_list}))
	}

	fn store_media_file(&self, name: &str, bytes: &[u8]) -> Result<(), Error> {
		let params = json!({"filename": name, "data": STANDARD.encode(bytes)});
		call_unit(self.channel, "storeMediaFile", &params)
	}

	fn sync(&self) -> Result<(), Error> {
		call_unit(self.channel, "sync", &json!({})).map_err(Error::of_sync)
	}

	fn sync_with_upload(&self) -> Result<(), Error> {
		call_unit(self.channel, "sync", &json!({"upload": true})).map_err(Error::of_sync)
	}

	fn update_model(&self, model: &Model) -> Result<(), Error> {
		let templates = json!({"model": {"name": model.name, "templates": template_map(model)}});
		call_unit(self.channel, "updateModelTemplates", &templates)?;
		let styling = json!({"model": {"name": model.name, "css": model.css}});
		call_unit(self.channel, "updateModelStyling", &styling)
	}

	fn update_note_fields(&self, note: u64, field: &BTreeMap<String, String>) -> Result<(), Error> {
		let params = json!({"note": {"id": note, "fields": field}});
		call_unit(self.channel, "updateNoteFields", &params)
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
