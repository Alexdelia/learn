use toml_edit::{DocumentMut, Item};

use crate::validate::Problem;

#[must_use]
pub fn picture_form_problem(text: &str) -> Option<Problem> {
	let document: DocumentMut = text.parse().ok()?;
	document
		.get("picture")
		.is_some_and(Item::is_value)
		.then_some(Problem::InlinePictureArray)
}
