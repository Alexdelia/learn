extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use anki::{CardInfo, Error, Model, NewNote, NoteInfo, Review};

const SYMBOL_ORD: u32 = 2;
const SYMBOL_FIELD: &str = "symbol";
const DEFAULT_DECK: &str = "Default";

#[derive(Debug)]
pub(crate) struct State {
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
	pub unreachable: bool,
	pub unreachable_after: Option<(String, u32)>,
	pub update_model_count: u32,
}

impl State {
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

	fn attach_cards(&mut self, info: &mut NoteInfo) {
		let has_symbol = info
			.field
			.get(SYMBOL_FIELD)
			.is_some_and(|value| !value.is_empty());
		let template_count = self
			.model_map
			.get(&info.model_name)
			.map_or(0, |model| model.template_list.len());
		for position in info.card_list.len()..template_count {
			let ord = u32::try_from(position).unwrap_or(u32::MAX);
			if ord != SYMBOL_ORD || has_symbol {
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

	pub(crate) fn count_toward_unreachable(&mut self, action: &str) {
		if let Some(trigger) = self.unreachable_after.as_mut()
			&& trigger.0 == action
		{
			if trigger.1 == 0 {
				self.unreachable = true;
				self.unreachable_after = None;
			} else {
				trigger.1 = trigger.1.saturating_sub(1);
			}
		}
	}

	pub(crate) fn model(&self, name: &str) -> Result<&Model, Error> {
		self.model_map.get(name).ok_or_else(model_not_found)
	}

	pub(crate) fn new() -> Self {
		Self {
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
			unreachable: false,
			unreachable_after: None,
			update_model_count: 0,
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
