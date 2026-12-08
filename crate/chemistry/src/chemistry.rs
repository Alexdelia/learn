extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Model, NoteInfo};
use item::TextField;
use store::Store;
use subject::{Adoption, Error, ItemView, Subject, SubjectName};

use crate::adopt::adopt;
use crate::load::load_all;
use crate::model::{CARD_LIST, load_model};
use crate::pull::pull;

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

	fn pull(&self, item_text: &str, note: &NoteInfo) -> Result<String, Error> {
		pull(item_text, note)
	}

	fn text_field_list(&self) -> Vec<String> {
		TextField::ALL.map(TextField::note_name).to_vec()
	}
}
