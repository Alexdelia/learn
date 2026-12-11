extern crate alloc;

use alloc::collections::BTreeMap;
use std::path::PathBuf;

use anki::NoteInfo;
use store::Store;

use crate::adoption::{AdoptedMedia, Adoption};
use crate::card_order::CardOrder;
use crate::error::Error;
use crate::item_view::ItemView;
use crate::media::Media;
use crate::subject::Subject;
use crate::subject_name::SubjectName;

struct Fake;

impl Subject for Fake {
	fn adopt(
		&self,
		_store: &Store,
		field: &BTreeMap<String, String>,
	) -> Result<Result<Adoption, String>, Error> {
		Ok(field.get("id").map_or_else(
			|| Err("no id".to_owned()),
			|id| {
				Ok(Adoption {
					hint: "fix it",
					id: id.clone(),
					index_write: None,
					media_list: vec![AdoptedMedia {
						anki_name: "a.jpg".to_owned(),
						label: "picture 1".to_owned(),
						path: format!("{id}/a.jpg"),
					}],
					text: String::new(),
				})
			},
		))
	}

	fn card_list(&self) -> &'static [&'static str] {
		&["only"]
	}

	fn id_separator(&self) -> char {
		'+'
	}

	fn load(&self, _store: &Store) -> Result<Vec<ItemView>, Error> {
		Ok(vec![ItemView {
			field: BTreeMap::new(),
			id: "x".to_owned(),
			media_list: vec![Media {
				anki_name: "a.jpg".to_owned(),
				path: "x/a.jpg".to_owned(),
			}],
			tag_list: Vec::new(),
			text: String::new(),
		}])
	}

	fn model(&self, _store: &Store) -> Result<anki::Model, Error> {
		Err(Error::Load("no model".to_owned()))
	}

	fn name(&self) -> SubjectName {
		SubjectName {
			deck: "learn::fake",
			dir: "fake",
			model: "learn-fake",
		}
	}

	fn order(&self, _store: &Store, view_list: &[ItemView]) -> Result<CardOrder, Error> {
		Ok(CardOrder::ByCard(
			view_list
				.iter()
				.map(|view| ((view.id.clone(), "only".to_owned()), 3))
				.collect(),
		))
	}

	fn pull(&self, item_text: &str, note: &NoteInfo) -> Result<String, Error> {
		Ok(format!("{item_text}{}", note.note_id))
	}

	fn remove(&self, _store: &Store, id: &str) -> Result<(), Error> {
		Err(Error::Load(format!("removed {id}")))
	}

	fn text_field_list(&self) -> Vec<String> {
		vec!["hook".to_owned()]
	}
}

#[test]
fn name_is_reachable_through_trait_object() {
	let subject: &dyn Subject = &Fake;

	assert_eq!(subject.name().dir, "fake");
}

#[test]
fn card_and_text_field_lists_are_reachable() {
	let subject: &dyn Subject = &Fake;

	assert_eq!(subject.card_list(), ["only"]);
	assert_eq!(subject.text_field_list(), ["hook"]);
}

#[test]
fn id_separator_is_reachable_through_trait_object() {
	let subject: &dyn Subject = &Fake;

	assert_eq!(subject.id_separator(), '+');
}

#[test]
fn load_and_model_are_reachable() {
	let subject: &dyn Subject = &Fake;
	let store = Store::new(PathBuf::new());

	let view_list = subject.load(&store).unwrap();

	assert_eq!(view_list[0].media_list[0].anki_name, "a.jpg");
	assert_eq!(
		subject.model(&store).unwrap_err(),
		Error::Load("no model".to_owned())
	);
}

#[test]
fn pull_is_reachable_through_trait_object() {
	let subject: &dyn Subject = &Fake;
	let note = NoteInfo {
		card_list: Vec::new(),
		field: BTreeMap::new(),
		model_name: "learn-fake".to_owned(),
		modified: 1,
		note_id: 7,
		tag_list: Vec::new(),
	};

	assert_eq!(subject.pull("text", &note).unwrap(), "text7");
}

#[test]
fn adopt_reports_adoption_or_reason() {
	let subject: &dyn Subject = &Fake;
	let store = Store::new(PathBuf::new());
	let adoptable = BTreeMap::from([("id".to_owned(), "x".to_owned())]);

	let adoption = subject.adopt(&store, &adoptable).unwrap().unwrap();

	assert_eq!(adoption.id, "x");
	assert_eq!(adoption.media_list[0].path, "x/a.jpg");
	assert_eq!(
		subject.adopt(&store, &BTreeMap::new()).unwrap(),
		Err("no id".to_owned())
	);
}

#[test]
fn order_is_reachable_through_trait_object() {
	let subject: &dyn Subject = &Fake;
	let store = Store::new(PathBuf::new());
	let view_list = subject.load(&store).unwrap();

	assert_eq!(
		subject.order(&store, &view_list).unwrap(),
		CardOrder::ByCard(BTreeMap::from([(("x".to_owned(), "only".to_owned()), 3)]))
	);
}

#[test]
fn remove_is_reachable_through_trait_object() {
	let subject: &dyn Subject = &Fake;
	let store = Store::new(PathBuf::new());

	assert_eq!(
		subject.remove(&store, "x").unwrap_err(),
		Error::Load("removed x".to_owned())
	);
}
