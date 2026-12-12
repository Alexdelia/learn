extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{
	CardInfo, Collection, Error, Flag, FsrsFit, Model, NewNote, NoteInfo, Review, SettingMap,
	SettingRead, Template,
};

use crate::collection::FakeCollection;
use crate::state::{card, fsrs, model, note, setting};

impl Collection for FakeCollection {
	fn add_model_field(&self, model: &str, field: &str) -> Result<(), Error> {
		model::add_field(&mut *self.open("add_model_field")?, model, field)
	}

	fn add_model_template(&self, model: &str, template: &Template) -> Result<(), Error> {
		model::add_template(&mut *self.open("add_model_template")?, model, template)
	}

	fn add_note(&self, note: &NewNote) -> Result<u64, Error> {
		note::add_note(&mut *self.open("add_note")?, note)
	}

	fn add_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error> {
		note::add_tags(&mut *self.open("add_tags")?, note_list, tag);
		Ok(())
	}

	fn cards_info(&self, card_list: &[u64]) -> Result<Vec<CardInfo>, Error> {
		let state = self.open("cards_info")?;
		Ok(card_list
			.iter()
			.filter_map(|card| state.card_map.get(card).copied())
			.collect())
	}

	fn create_deck(&self, name: &str) -> Result<(), Error> {
		self.open("create_deck")?.deck_set.extend([name.to_owned()]);
		Ok(())
	}

	fn create_model(&self, model: &Model) -> Result<(), Error> {
		model::create_model(&mut *self.open("create_model")?, model)
	}

	fn delete_notes(&self, note_list: &[u64]) -> Result<(), Error> {
		note::delete_notes(&mut *self.open("delete_notes")?, note_list);
		Ok(())
	}

	fn find_notes(&self, query: &str) -> Result<Vec<u64>, Error> {
		note::find_notes(&*self.open("find_notes")?, query)
	}

	fn has_unsynced_schema_change(&self) -> Result<bool, Error> {
		Ok(self
			.open("has_unsynced_schema_change")?
			.sync_gate
			.schema_changed)
	}

	fn model_field_names(&self, model: &str) -> Result<Vec<String>, Error> {
		let state = self.open("model_field_names")?;
		Ok(model::model_of(&state, model)?.field_list.clone())
	}

	fn model_names(&self) -> Result<Vec<String>, Error> {
		Ok(self
			.open("model_names")?
			.model_map
			.keys()
			.cloned()
			.collect())
	}

	fn model_styling(&self, model: &str) -> Result<String, Error> {
		let state = self.open("model_styling")?;
		Ok(model::model_of(&state, model)?.css.clone())
	}

	fn model_templates(&self, model: &str) -> Result<Vec<Template>, Error> {
		let state = self.open("model_templates")?;
		Ok(model::model_of(&state, model)?.template_list.clone())
	}

	fn notes_info(&self, note_list: &[u64]) -> Result<Vec<NoteInfo>, Error> {
		let state = self.open("notes_info")?;
		Ok(note_list
			.iter()
			.filter_map(|note| state.note_map.get(note).cloned())
			.collect())
	}

	fn optimize_fsrs(&self, deck: &str) -> Result<FsrsFit, Error> {
		Ok(fsrs::optimize(&mut *self.open("optimize_fsrs")?, deck))
	}

	fn remove_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error> {
		note::remove_tags(&mut *self.open("remove_tags")?, note_list, tag);
		Ok(())
	}

	fn retrieve_media_file(&self, name: &str) -> Result<Option<Vec<u8>>, Error> {
		Ok(self
			.open("retrieve_media_file")?
			.media_map
			.get(name)
			.cloned())
	}

	fn reviews_of_cards(&self, card_list: &[u64]) -> Result<BTreeMap<u64, Vec<Review>>, Error> {
		let state = self.open("reviews_of_cards")?;
		Ok(card_list
			.iter()
			.map(|card| {
				(
					*card,
					state.review_map.get(card).cloned().unwrap_or_default(),
				)
			})
			.collect())
	}

	fn set_card_flag(&self, card: u64, flag: Option<Flag>) -> Result<(), Error> {
		card::set_card_flag(&mut *self.open("set_card_flag")?, card, flag);
		Ok(())
	}

	fn set_new_position(&self, card: u64, position: u32) -> Result<(), Error> {
		card::set_new_position(&mut *self.open("set_new_position")?, card, position);
		Ok(())
	}

	fn set_settings(&self, deck_list: &[&str], setting: &SettingMap) -> Result<(), Error> {
		setting::merge(&mut *self.open("set_settings")?, deck_list, setting)
	}

	fn settings(&self, deck_list: &[&str]) -> Result<SettingRead, Error> {
		Ok(setting::read(&mut *self.open("settings")?, deck_list))
	}

	fn store_media_file(&self, name: &str, bytes: &[u8]) -> Result<(), Error> {
		self.open("store_media_file")?
			.media_map
			.extend([(name.to_owned(), bytes.to_vec())]);
		Ok(())
	}

	fn sync(&self) -> Result<(), Error> {
		let mut state = self.open("sync")?;
		state.sync_gate.check()?;
		state.sync_count = state.sync_count.saturating_add(1);
		Ok(())
	}

	fn sync_with_upload(&self) -> Result<(), Error> {
		let mut state = self.open("sync_with_upload")?;
		state.sync_gate.upload_done();
		state.upload_count = state.upload_count.saturating_add(1);
		Ok(())
	}

	fn update_model(&self, model: &Model) -> Result<(), Error> {
		model::update_model(&mut *self.open("update_model")?, model)
	}

	fn update_note_fields(&self, note: u64, field: &BTreeMap<String, String>) -> Result<(), Error> {
		note::update_fields(&mut *self.open("update_note_fields")?, note, field)
	}
}
