use store::Store;
use toml_edit::DocumentMut;

use crate::error::Error;

pub(crate) const LEARN_FILE: &str = "anki/learn.toml";

pub(crate) fn learn_document(store: &Store) -> Result<Option<DocumentMut>, Error> {
	store
		.read_text(LEARN_FILE)?
		.map(|text| text.parse().map_err(|error| parse_error(&error)))
		.transpose()
}

pub(crate) fn parse_error(message: &impl ToString) -> Error {
	Error::Parse {
		file: LEARN_FILE.to_owned(),
		message: message.to_string(),
	}
}
