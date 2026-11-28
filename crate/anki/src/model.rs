#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Template {
	pub back: String,
	pub front: String,
	pub name: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Model {
	pub css: String,
	pub field_list: Vec<String>,
	pub name: String,
	pub template_list: Vec<Template>,
}
