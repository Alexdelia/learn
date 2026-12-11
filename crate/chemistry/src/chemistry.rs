extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Model, NoteInfo};
use item::TextField;
use store::Store;
use subject::{Adoption, CardOrder, Error, ItemView, Subject, SubjectName};

use crate::adopt::adopt;
use crate::load::load_all;
use crate::model::{CARD_LIST, load_model};
use crate::note_order::note_order;
use crate::pull::pull;
use crate::remove::remove;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Chemistry;

impl Subject for Chemistry {
	fn adopt(
		&self,
		store: &Store,
		field: &BTreeMap<String, String>,
	) -> Result<Result<Adoption, String>, Error> {
		adopt(store, field)
	}

	fn card_list(&self) -> &'static [&'static str] {
		&CARD_LIST
	}

	fn id_separator(&self) -> char {
		'-'
	}

	fn load(&self, store: &Store) -> Result<Vec<ItemView>, Error> {
		load_all(store, self.name().model)
	}

	fn model(&self, store: &Store) -> Result<Model, Error> {
		load_model(store, &self.name())
	}

	fn name(&self) -> SubjectName {
		SubjectName {
			deck: "learn::chemistry",
			dir: "chemistry",
			model: "learn-chemistry",
		}
	}

	fn order(&self, store: &Store, view_list: &[ItemView]) -> Result<CardOrder, Error> {
		note_order(store, view_list)
	}

	fn pull(&self, item_text: &str, note: &NoteInfo) -> Result<String, Error> {
		pull(item_text, note)
	}

	fn remove(&self, store: &Store, id: &str) -> Result<(), Error> {
		remove(store, id)
	}

	fn text_field_list(&self) -> Vec<String> {
		TextField::ALL.map(TextField::note_name).to_vec()
	}
}
