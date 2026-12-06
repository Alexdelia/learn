extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use anki::{CardInfo, Model, NoteInfo, Review, SettingMap};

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
	pub fsrs_fit: Option<Vec<f64>>,
	pub media_map: BTreeMap<String, Vec<u8>>,
	pub model_map: BTreeMap<String, Model>,
	pub next_id: u64,
	pub note_map: BTreeMap<u64, NoteInfo>,
	pub off_own_preset: BTreeMap<String, String>,
	pub optimize_count: u32,
	pub position_map: BTreeMap<u64, u32>,
	pub review_map: BTreeMap<u64, Vec<Review>>,
	pub setting_map: SettingMap,
	pub sync_count: u32,
	pub sync_gate: SyncGate,
	pub update_model_count: u32,
	pub upload_count: u32,
}

impl State {
	pub(crate) fn new() -> Self {
		Self {
			bridge_down: false,
			bridge_down_after: None,
			card_map: BTreeMap::new(),
			clock: 0,
			deck_of: BTreeMap::new(),
			deck_set: BTreeSet::from([DEFAULT_DECK.to_owned()]),
			failure: None,
			fsrs_fit: None,
			media_map: BTreeMap::new(),
			model_map: BTreeMap::new(),
			next_id: 0,
			note_map: BTreeMap::new(),
			off_own_preset: BTreeMap::new(),
			optimize_count: 0,
			position_map: BTreeMap::new(),
			review_map: BTreeMap::new(),
			setting_map: BTreeMap::new(),
			sync_count: 0,
			sync_gate: SyncGate::default(),
			update_model_count: 0,
			upload_count: 0,
		}
	}
}
