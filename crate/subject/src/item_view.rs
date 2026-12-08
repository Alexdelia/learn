extern crate alloc;

use alloc::collections::BTreeMap;

use crate::media::Media;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemView {
	pub field: BTreeMap<String, String>,
	pub id: String,
	pub media_list: Vec<Media>,
	pub tag_list: Vec<String>,
	pub text: String,
}
