extern crate alloc;

use alloc::collections::BTreeMap;
use std::path::PathBuf;

use store::Store;

use crate::error::Error;
use crate::item_view::ItemView;
use crate::media::Media;
use crate::subject::Subject;
use crate::subject_name::SubjectName;

struct Fake;

impl Subject for Fake {
	fn card_list(&self) -> &'static [&'static str] {
		&["only"]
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
