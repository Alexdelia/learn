extern crate alloc;

use alloc::collections::BTreeMap;

use anki::NoteInfo;
use store::Store;

use crate::adoption::Adoption;
use crate::card_order::CardOrder;
use crate::error::Error;
use crate::item_view::ItemView;
use crate::subject_name::SubjectName;

pub trait Subject {
	fn adopt(
		&self,
		store: &Store,
		field: &BTreeMap<String, String>,
	) -> Result<Result<Adoption, String>, Error>;
	fn card_list(&self) -> &'static [&'static str];
	fn id_separator(&self) -> char;
	fn load(&self, store: &Store) -> Result<Vec<ItemView>, Error>;
	fn model(&self, store: &Store) -> Result<anki::Model, Error>;
	fn name(&self) -> SubjectName;
	fn order(&self, store: &Store, view_list: &[ItemView]) -> Result<CardOrder, Error>;
	fn pull(&self, item_text: &str, note: &NoteInfo) -> Result<String, Error>;
	fn remove(&self, store: &Store, id: &str) -> Result<(), Error>;
	fn text_field_list(&self) -> Vec<String>;
}
