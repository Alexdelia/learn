use crate::file_write::FileWrite;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdoptedMedia {
	pub anki_name: String,
	pub label: String,
	pub path: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Adoption {
	pub hint: &'static str,
	pub id: String,
	pub index_write: Option<FileWrite>,
	pub media_list: Vec<AdoptedMedia>,
	pub text: String,
}
