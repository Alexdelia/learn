use store::Store;

use crate::error::Error;
use crate::learn_file::{learn_document, parse_error};

const KEY: &str = "desktop_profile";

pub(crate) fn desktop_profile(store: &Store) -> Result<Option<String>, Error> {
	let Some(document) = learn_document(store)? else {
		return Ok(None);
	};
	document
		.get(KEY)
		.map(|item| {
			item.as_str()
				.map(str::to_owned)
				.ok_or_else(|| parse_error(&format!("{KEY}: not a string")))
		})
		.transpose()
}
