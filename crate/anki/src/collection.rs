extern crate alloc;

use alloc::collections::BTreeMap;

use crate::card::{CardInfo, Review};
use crate::error::Error;
use crate::flag::Flag;
use crate::fsrs_fit::FsrsFit;
use crate::model::{Model, Template};
use crate::note::{NewNote, NoteInfo};
use crate::setting::{SettingMap, SettingRead};

pub trait Collection {
	fn add_model_field(&self, model: &str, field: &str) -> Result<(), Error>;
	fn add_model_template(&self, model: &str, template: &Template) -> Result<(), Error>;
	fn add_note(&self, note: &NewNote) -> Result<u64, Error>;
	fn add_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error>;
	fn cards_info(&self, card_list: &[u64]) -> Result<Vec<CardInfo>, Error>;
	fn create_deck(&self, name: &str) -> Result<(), Error>;
	fn create_model(&self, model: &Model) -> Result<(), Error>;
	fn delete_notes(&self, note_list: &[u64]) -> Result<(), Error>;
	fn find_notes(&self, query: &str) -> Result<Vec<u64>, Error>;
	fn has_unsynced_schema_change(&self) -> Result<bool, Error>;
	fn model_field_names(&self, model: &str) -> Result<Vec<String>, Error>;
	fn model_names(&self) -> Result<Vec<String>, Error>;
	fn model_styling(&self, model: &str) -> Result<String, Error>;
	fn model_templates(&self, model: &str) -> Result<Vec<Template>, Error>;
	fn notes_info(&self, note_list: &[u64]) -> Result<Vec<NoteInfo>, Error>;
	fn optimize_fsrs(&self, deck: &str) -> Result<FsrsFit, Error>;
	fn remove_tags(&self, note_list: &[u64], tag: &str) -> Result<(), Error>;
	fn retrieve_media_file(&self, name: &str) -> Result<Option<Vec<u8>>, Error>;
	fn reviews_of_cards(&self, card_list: &[u64]) -> Result<BTreeMap<u64, Vec<Review>>, Error>;
	fn set_card_flag(&self, card: u64, flag: Option<Flag>) -> Result<(), Error>;
	fn set_new_position(&self, card: u64, position: u32) -> Result<(), Error>;
	fn set_settings(&self, deck_list: &[&str], setting: &SettingMap) -> Result<(), Error>;
	fn settings(&self, deck_list: &[&str]) -> Result<SettingRead, Error>;
	fn store_media_file(&self, name: &str, bytes: &[u8]) -> Result<(), Error>;
	fn sync(&self) -> Result<(), Error>;
	fn sync_with_upload(&self) -> Result<(), Error>;
	fn update_model(&self, model: &Model) -> Result<(), Error>;
	fn update_note_fields(&self, note: u64, field: &BTreeMap<String, String>) -> Result<(), Error>;
}
