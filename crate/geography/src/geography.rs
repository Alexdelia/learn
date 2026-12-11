extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Model, NoteInfo};
use store::Store;
use subject::{Adoption, CardOrder, Error, ItemView, Subject, SubjectName};

use crate::card_order::card_order;
use crate::load::load_all;
use crate::model::{CARD_LIST, load_model};
use crate::pull::pull;
use crate::remove::remove;

const ADOPT_REFUSAL: &str = "geography entries are created in the repo";
const TEXT_FIELD_LIST: [&str; 13] = [
	"hook",
	"caption_1",
	"caption_2",
	"caption_3",
	"caption_4",
	"caption_5",
	"caption_6",
	"description_1",
	"description_2",
	"description_3",
	"description_4",
	"description_5",
	"description_6",
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Geography;

impl Subject for Geography {
	fn adopt(
		&self,
		_store: &Store,
		_field: &BTreeMap<String, String>,
	) -> Result<Result<Adoption, String>, Error> {
		Ok(Err(ADOPT_REFUSAL.to_owned()))
	}

	fn card_list(&self) -> &'static [&'static str] {
		&CARD_LIST
	}

	fn load(&self, store: &Store) -> Result<Vec<ItemView>, Error> {
		load_all(store, self.name().model)
	}

	fn model(&self, store: &Store) -> Result<Model, Error> {
		load_model(store, &self.name())
	}

	fn name(&self) -> SubjectName {
		SubjectName {
			deck: "learn::geography",
			dir: "geography",
			model: "learn-geography",
		}
	}

	fn order(&self, store: &Store, view_list: &[ItemView]) -> Result<CardOrder, Error> {
		card_order(store, view_list)
	}

	fn pull(&self, item_text: &str, note: &NoteInfo) -> Result<String, Error> {
		pull(item_text, note)
	}

	fn remove(&self, store: &Store, id: &str) -> Result<(), Error> {
		remove(store, id)
	}

	fn text_field_list(&self) -> Vec<String> {
		TEXT_FIELD_LIST.map(str::to_owned).to_vec()
	}
}
