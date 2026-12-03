extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use anki::{CardInfo, Error, Model, NewNote, NoteInfo, Review, Template};

use crate::card_rule::makes_card;
use crate::sync_gate::SyncGate;

const DEFAULT_DECK: &str = "Default";

#[derive(Debug)]
pub(crate) struct State {
	pub bridge_down: bool,
	pub bridge_down_after: Option<(String, u32)>,
	pub card_map: BTreeMap<u64, CardInfo>,
	pub clock: i64,
	pub deck_of: BTreeMap<u64, String>,
	pub deck_set: BTreeSet<String>,
	pub failure: Option<(String, u32)>,
	pub media_map: BTreeMap<String, Vec<u8>>,
	pub model_map: BTreeMap<String, Model>,
	pub next_id: u64,
	pub note_map: BTreeMap<u64, NoteInfo>,
	pub position_map: BTreeMap<u64, u32>,
	pub review_map: BTreeMap<u64, Vec<Review>>,
	pub sync_count: u32,
	pub sync_gate: SyncGate,
	pub update_model_count: u32,
	pub upload_count: u32,
}

impl State {
	pub(crate) fn add_field(&mut self, model: &str, field: &str) -> Result<(), Error> {
		let stored = self.model_map.get_mut(model).ok_or_else(model_not_found)?;
		if stored.field_list.iter().any(|existing| existing == field) {
			return Err(Error::Anki(format!("field already exists: {field}")));
		}
		stored.field_list.push(field.to_owned());
		self.sync_gate.schema_changed = true;
		for info in self
			.note_map
			.values_mut()
			.filter(|info| info.model_name == model)
		{
			info.field.extend([(field.to_owned(), String::new())]);
		}
		Ok(())
	}

	pub(crate) fn add_note(&mut self, new: &NewNote) -> Result<u64, Error> {
		if !self.deck_set.contains(&new.deck) {
			return Err(Error::Anki(format!("deck was not found: {}", new.deck)));
		}
		if !self.model_map.contains_key(&new.model) {
			return Err(Error::Anki(format!("model was not found: {}", new.model)));
		}
		let id = self.next_id();
		let mut info = NoteInfo {
			card_list: Vec::new(),
			field: new.field.clone(),
			model_name: new.model.clone(),
			modified: 0,
			note_id: id,
			tag_list: new.tag_list.clone(),
		};
		info.modified = self.tick();
		self.attach_cards(&mut info);
		self.note_map.extend([(id, info)]);
		self.deck_of.extend([(id, new.deck.clone())]);
		Ok(id)
	}

	pub(crate) fn add_template(&mut self, model: &str, template: &Template) -> Result<(), Error> {
		let stored = self.model_map.get_mut(model).ok_or_else(model_not_found)?;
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
		self.sync_gate.schema_changed = true;
		let mut note_list: Vec<NoteInfo> = self
			.note_map
			.values()
			.filter(|info| info.model_name == model)
			.cloned()
			.collect();
		for info in &mut note_list {
			self.attach_cards(info);
		}
		self.note_map
			.extend(note_list.into_iter().map(|info| (info.note_id, info)));
		Ok(())
	}

	fn attach_cards(&mut self, info: &mut NoteInfo) {
		for (front, ord) in self.front_list(info).iter().zip(0_u32..) {
			if makes_card(front, &info.field) && !self.has_card(info, ord) {
				let card_id = self.next_id();
				let card = CardInfo {
					card_id,
					due: i64::try_from(card_id).unwrap_or_default(),
					interval: 0,
					lapses: 0,
					new: true,
					note_id: info.note_id,
					ord,
				};
				self.card_map.extend([(card_id, card)]);
				info.card_list.push(card_id);
			}
		}
	}

	fn card_is_filled(&self, card: &CardInfo) -> bool {
		self.note_map.get(&card.note_id).is_some_and(|info| {
			self.front_list(info)
				.iter()
				.zip(0_u32..)
				.any(|(front, ord)| ord == card.ord && makes_card(front, &info.field))
		})
	}

	pub(crate) fn check_failure(&mut self, action: &str) -> Result<(), Error> {
		if let Some(failure) = self.failure.as_mut()
			&& failure.0 == action
		{
			if failure.1 == 0 {
				return Err(Error::Anki(format!(
					"fake collection: forced failure of {action}"
				)));
			}
			failure.1 = failure.1.saturating_sub(1);
		}
		Ok(())
	}

	pub(crate) fn count_toward_bridge_down(&mut self, action: &str) {
		if let Some(trigger) = self.bridge_down_after.as_mut()
			&& trigger.0 == action
		{
			if trigger.1 == 0 {
				self.bridge_down = true;
				self.bridge_down_after = None;
			} else {
				trigger.1 = trigger.1.saturating_sub(1);
			}
		}
	}

	pub(crate) fn empty_cards(&mut self) {
		let empty_list: Vec<u64> = self
			.card_map
			.values()
			.filter(|card| !self.card_is_filled(card))
			.map(|card| card.card_id)
			.collect();
		self.card_map.retain(|card, _| !empty_list.contains(card));
		for info in self.note_map.values_mut() {
			info.card_list.retain(|card| !empty_list.contains(card));
		}
	}

	fn front_list(&self, info: &NoteInfo) -> Vec<String> {
		self.model_map
			.get(&info.model_name)
			.map_or_default(|model| {
				model
					.template_list
					.iter()
					.map(|template| template.front.clone())
					.collect()
			})
	}

	fn has_card(&self, info: &NoteInfo, ord: u32) -> bool {
		info.card_list.iter().any(|card| {
			self.card_map
				.get(card)
				.is_some_and(|found| found.ord == ord)
		})
	}

	pub(crate) fn model(&self, name: &str) -> Result<&Model, Error> {
		self.model_map.get(name).ok_or_else(model_not_found)
	}

	pub(crate) fn new() -> Self {
		Self {
			bridge_down: false,
			bridge_down_after: None,
			card_map: BTreeMap::new(),
			clock: 0,
			deck_of: BTreeMap::new(),
			deck_set: BTreeSet::from([DEFAULT_DECK.to_owned()]),
			failure: None,
			media_map: BTreeMap::new(),
			model_map: BTreeMap::new(),
			next_id: 0,
			note_map: BTreeMap::new(),
			position_map: BTreeMap::new(),
			review_map: BTreeMap::new(),
			sync_count: 0,
			sync_gate: SyncGate::default(),
			update_model_count: 0,
			upload_count: 0,
		}
	}

	const fn next_id(&mut self) -> u64 {
		self.next_id = self.next_id.saturating_add(1);
		self.next_id
	}

	pub(crate) const fn tick(&mut self) -> i64 {
		self.clock = self.clock.saturating_add(1);
		self.clock
	}

	pub(crate) fn touch(&mut self, note: u64) {
		let modified = self.tick();
		if let Some(info) = self.note_map.get_mut(&note) {
			info.modified = modified;
		}
	}

	pub(crate) fn update_fields(
		&mut self,
		note: u64,
		field: &BTreeMap<String, String>,
	) -> Result<(), Error> {
		let mut info = self
			.note_map
			.remove(&note)
			.ok_or_else(|| Error::Anki(format!("note was not found: {note}")))?;
		info.field.extend(
			field
				.iter()
				.map(|(key, value)| (key.clone(), value.clone())),
		);
		info.modified = self.tick();
		self.attach_cards(&mut info);
		self.note_map.extend([(note, info)]);
		Ok(())
	}

	pub(crate) fn update_model(&mut self, model: &Model) -> Result<(), Error> {
		let stored = self
			.model_map
			.get_mut(&model.name)
			.ok_or_else(model_not_found)?;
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
		self.update_model_count = self.update_model_count.saturating_add(1);
		Ok(())
	}
}

fn model_not_found() -> Error {
	Error::Anki("model was not found".to_owned())
}
