extern crate alloc;

use alloc::collections::BTreeMap;
use core::cell::RefCell;

use anki::{Model, NoteInfo, Template};
use store::Store;
use subject::{Adoption, CardOrder, Error, ItemView, Subject, SubjectName};

const CARD_LIST: [&str; 2] = ["flag", "map"];

#[derive(Clone, Debug)]
pub struct FakeSubject {
	name: SubjectName,
	order: Result<CardOrder, Error>,
	order_view_id_list: RefCell<Vec<Vec<String>>>,
}

impl FakeSubject {
	#[must_use]
	pub const fn alpha() -> Self {
		Self::named(SubjectName {
			deck: "learn::alpha",
			dir: "alpha",
			model: "learn-alpha",
		})
	}

	#[must_use]
	pub const fn beta() -> Self {
		Self::named(SubjectName {
			deck: "learn::beta",
			dir: "beta",
			model: "learn-beta",
		})
	}

	#[must_use]
	pub const fn named(name: SubjectName) -> Self {
		Self {
			name,
			order: Ok(CardOrder::ByNote(BTreeMap::new())),
			order_view_id_list: RefCell::new(Vec::new()),
		}
	}

	#[must_use]
	pub fn order_view_id_list(&self) -> Vec<Vec<String>> {
		self.order_view_id_list.borrow().clone()
	}

	#[must_use]
	pub fn with_order(self, order: Result<CardOrder, Error>) -> Self {
		Self { order, ..self }
	}
}

impl Subject for FakeSubject {
	fn adopt(
		&self,
		_store: &Store,
		_field: &BTreeMap<String, String>,
	) -> Result<Result<Adoption, String>, Error> {
		Ok(Err("fake".to_owned()))
	}

	fn card_list(&self) -> &'static [&'static str] {
		&CARD_LIST
	}

	fn id_separator(&self) -> char {
		'-'
	}

	fn load(&self, store: &Store) -> Result<Vec<ItemView>, Error> {
		Ok(store.item_id_list()?.into_iter().map(view).collect())
	}

	fn model(&self, _store: &Store) -> Result<Model, Error> {
		Ok(Model {
			css: String::new(),
			field_list: vec!["id".to_owned()],
			name: self.name.model.to_owned(),
			template_list: CARD_LIST.iter().map(|name| template(name)).collect(),
		})
	}

	fn name(&self) -> SubjectName {
		self.name
	}

	fn order(&self, _store: &Store, view_list: &[ItemView]) -> Result<CardOrder, Error> {
		self.order_view_id_list
			.borrow_mut()
			.push(view_list.iter().map(|view| view.id.clone()).collect());
		self.order.clone()
	}

	fn pull(&self, item_text: &str, _note: &NoteInfo) -> Result<String, Error> {
		Ok(item_text.to_owned())
	}

	fn remove(&self, store: &Store, id: &str) -> Result<(), Error> {
		Ok(store.remove_item(id)?)
	}

	fn text_field_list(&self) -> Vec<String> {
		Vec::new()
	}
}

fn template(name: &str) -> Template {
	Template {
		back: "{{id}}".to_owned(),
		front: "{{id}}".to_owned(),
		name: name.to_owned(),
	}
}

fn view(id: String) -> ItemView {
	ItemView {
		field: BTreeMap::from([("id".to_owned(), id.clone())]),
		media_list: Vec::new(),
		tag_list: Vec::new(),
		text: format!("id = \"{id}\"\n"),
		id,
	}
}
