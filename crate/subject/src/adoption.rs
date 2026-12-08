#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdoptedMedia {
	pub anki_name: String,
	pub label: String,
	pub path: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Adoption {
	pub id: String,
	pub index_text: Option<String>,
	pub media_list: Vec<AdoptedMedia>,
	pub text: String,
}
