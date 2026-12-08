use store::Store;

use crate::error::Error;
use crate::item_view::ItemView;
use crate::subject_name::SubjectName;

pub trait Subject {
	fn card_list(&self) -> &'static [&'static str];
	fn load(&self, store: &Store) -> Result<Vec<ItemView>, Error>;
	fn model(&self, store: &Store) -> Result<anki::Model, Error>;
	fn name(&self) -> SubjectName;
	fn text_field_list(&self) -> Vec<String>;
}
