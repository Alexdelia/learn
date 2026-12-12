use core::cell::{RefCell, RefMut};

use anki::{Error, Flag, Review, SettingMap};

use crate::state::State;
use crate::state::card::{empty_cards, set_card_flag};
use crate::state::failure::{check_failure, count_toward_bridge_down};
use crate::state::note::delete_notes;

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
	pub const BRIDGE_DOWN: &str = "fake collection: bridge down";

	pub fn bridge_down_after(&self, action: &str, skip: u32) {
		self.state.borrow_mut().bridge_down_after = Some((action.to_owned(), skip));
	}

	#[must_use]
	pub fn css_of(&self, model: &str) -> Option<String> {
		self.state
			.borrow()
			.model_map
			.get(model)
			.map(|found| found.css.clone())
	}

	pub fn delete_note(&self, note: u64) {
		delete_notes(&mut self.state.borrow_mut(), &[note]);
	}

	pub fn empty_cards(&self) {
		empty_cards(&mut self.state.borrow_mut());
	}

	pub fn fail_call(&self, action: &str, skip: u32) {
		self.state.borrow_mut().failure = Some((action.to_owned(), skip));
	}

	pub fn flag_card(&self, card: u64, flag: Option<Flag>) {
		set_card_flag(&mut self.state.borrow_mut(), card, flag);
	}

	#[must_use]
	pub fn flag_of(&self, card: u64) -> Option<Flag> {
		self.state.borrow().card_map.get(&card)?.flag
	}

	pub fn move_off_own_preset(&self, deck: &str, preset: &str) {
		self.state
			.borrow_mut()
			.off_own_preset
			.extend([(deck.to_owned(), preset.to_owned())]);
	}

	#[must_use]
	pub fn new() -> Self {
		Self {
			state: RefCell::new(State::new()),
		}
	}

	pub(super) fn open(&self, action: &str) -> Result<RefMut<'_, State>, Error> {
		let mut state = self.state.borrow_mut();
		if state.bridge_down {
			return Err(Error::Bridge(Self::BRIDGE_DOWN.to_owned()));
		}
		check_failure(&mut state, action)?;
		count_toward_bridge_down(&mut state, action);
		Ok(state)
	}

	#[must_use]
	pub fn optimize_count(&self) -> u32 {
		self.state.borrow().optimize_count
	}

	#[must_use]
	pub fn position(&self, card: u64) -> Option<u32> {
		self.state.borrow().position_map.get(&card).copied()
	}

	pub fn require_full_sync(&self) {
		self.state.borrow_mut().sync_gate.full_sync_required = true;
	}

	pub fn seed_fsrs_fit(&self, weight: Vec<f64>) {
		self.state.borrow_mut().fsrs_fit = Some(weight);
	}

	pub fn seed_reviews(&self, card: u64, review_list: Vec<Review>) {
		self.state
			.borrow_mut()
			.review_map
			.extend([(card, review_list)]);
	}

	pub fn seed_settings(&self, setting: SettingMap) {
		self.state.borrow_mut().setting_map = setting;
	}

	pub fn set_bridge_down(&self) {
		self.state.borrow_mut().bridge_down = true;
	}

	pub fn set_bridge_up(&self) {
		self.state.borrow_mut().bridge_down = false;
	}

	pub fn set_card_state(&self, card: u64, new: bool, interval: i64, lapses: u32) {
		if let Some(info) = self.state.borrow_mut().card_map.get_mut(&card) {
			info.new = new;
			info.interval = interval;
			info.lapses = lapses;
		}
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

	#[must_use]
	pub fn update_model_count(&self) -> u32 {
		self.state.borrow().update_model_count
	}

	#[must_use]
	pub fn upload_count(&self) -> u32 {
		self.state.borrow().upload_count
	}
}
