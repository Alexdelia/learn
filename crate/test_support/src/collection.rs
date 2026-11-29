use core::cell::{RefCell, RefMut};
extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{CardInfo, Collection, Error, Model, NewNote, NoteInfo, Review};

use crate::query::Query;
use crate::state::State;

#[derive(Debug)]
pub struct FakeCollection {
	state: RefCell<State>,
}

impl Default for FakeCollection {
	fn default() -> Self {
		Self::new()
	}
}

impl FakeCollection {
	#[must_use]
	pub fn css_of(&self, model: &str) -> Option<String> {
		self.state
			.borrow()
			.model_map
			.get(model)
			.map(|found| found.css.clone())
	}

	pub fn fail_call(&self, action: &str, skip: u32) {
		self.state.borrow_mut().failure = Some((action.to_owned(), skip));
	}

	#[must_use]
	pub fn new() -> Self {
		Self {
			state: RefCell::new(State::new()),
		}
	}

	fn open(&self, action: &str) -> Result<RefMut<'_, State>, Error> {
		let mut state = self.state.borrow_mut();
		if state.unreachable {
			return Err(Error::Unreachable);
		}
		state.check_failure(action)?;
		Ok(state)
	}

	#[must_use]
	pub fn position(&self, card: u64) -> Option<u32> {
		self.state.borrow().position_map.get(&card).copied()
	}

	pub fn seed_reviews(&self, card: u64, review_list: Vec<Review>) {
		self.state
			.borrow_mut()
			.review_map
			.extend([(card, review_list)]);
	}

	pub fn set_card_state(&self, card: u64, new: bool, interval: i64, lapses: u32) {
		if let Some(info) = self.state.borrow_mut().card_map.get_mut(&card) {
			info.new = new;
			info.interval = interval;
			info.lapses = lapses;
		}
	}

	pub fn set_unreachable(&self) {
		self.state.borrow_mut().unreachable = true;
	}

	#[must_use]
	pub fn sync_count(&self) -> u32 {
		self.state.borrow().sync_count
	}

	#[must_use]
	pub fn template_of(&self, model: &str, name: &str) -> Option<(String, String)> {
		let state = self.state.borrow();
		let found = state.model_map.get(model)?;
		found
			.template_list
			.iter()
			.find(|template| template.name == name)
			.map(|template| (template.front.clone(), template.back.clone()))
	}
}

impl Collection for FakeCollection {
	fn add_note(&self, note: &NewNote) -> Result<u64, Error> {
		self.open("add_note")?.add_note(note)
	}

	fn add_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error> {
		let mut state = self.open("add_tags")?;
		for note in note_list {
			if let Some(info) = state.note_map.get_mut(note)
				&& !info.tag_list.iter().any(|existing| existing == tag)
			{
				info.tag_list.push(tag.to_owned());
			}
			state.touch(*note);
		}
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
		let mut state = self.open("create_model")?;
		if state.model_map.contains_key(&model.name) {
			return Err(Error::Anki("Model name already exists".to_owned()));
		}
		state
			.model_map
			.extend([(model.name.clone(), model.clone())]);
		Ok(())
	}

	fn deck_names(&self) -> Result<Vec<String>, Error> {
		Ok(self.open("deck_names")?.deck_set.iter().cloned().collect())
	}

	fn find_notes(&self, query: &str) -> Result<Vec<u64>, Error> {
		let state = self.open("find_notes")?;
		let parsed = Query::parse(query)?;
		Ok(state
			.note_map
			.values()
			.filter(|note| {
				let deck = state.deck_of.get(&note.note_id).map_or("", String::as_str);
				parsed.matches(note, deck)
			})
			.map(|note| note.note_id)
			.collect())
	}

	fn model_field_names(&self, model: &str) -> Result<Vec<String>, Error> {
		self.open("model_field_names")?
			.model_map
			.get(model)
			.map(|found| found.field_list.clone())
			.ok_or_else(|| Error::Anki("model was not found".to_owned()))
	}

	fn model_names(&self) -> Result<Vec<String>, Error> {
		Ok(self
			.open("model_names")?
			.model_map
			.keys()
			.cloned()
			.collect())
	}

	fn notes_info(&self, note_list: &[u64]) -> Result<Vec<NoteInfo>, Error> {
		let state = self.open("notes_info")?;
		Ok(note_list
			.iter()
			.filter_map(|note| state.note_map.get(note).cloned())
			.collect())
	}

	fn remove_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error> {
		let mut state = self.open("remove_tags")?;
		for note in note_list {
			if let Some(info) = state.note_map.get_mut(note) {
				info.tag_list.retain(|existing| existing != tag);
			}
			state.touch(*note);
		}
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

	fn set_new_position(&self, card: u64, position: u32) -> Result<(), Error> {
		let mut state = self.open("set_new_position")?;
		state.position_map.extend([(card, position)]);
		if let Some(info) = state.card_map.get_mut(&card) {
			info.due = i64::from(position);
		}
		Ok(())
	}

	fn store_media_file(&self, name: &str, bytes: &[u8]) -> Result<(), Error> {
		self.open("store_media_file")?
			.media_map
			.extend([(name.to_owned(), bytes.to_vec())]);
		Ok(())
	}

	fn sync(&self) -> Result<(), Error> {
		let mut state = self.open("sync")?;
		state.sync_count = state.sync_count.saturating_add(1);
		Ok(())
	}

	fn update_model(&self, model: &Model) -> Result<(), Error> {
		let mut state = self.open("update_model")?;
		let stored = state
			.model_map
			.get_mut(&model.name)
			.ok_or_else(|| Error::Anki("model was not found".to_owned()))?;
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
		Ok(())
	}

	fn update_note_fields(&self, note: u64, field: &BTreeMap<String, String>) -> Result<(), Error> {
		self.open("update_note_fields")?.update_fields(note, field)
	}
}
