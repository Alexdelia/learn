use store::Store;
use toml_edit::DocumentMut;

use crate::error::Error;

const LEARN_FILE: &str = "anki/learn.toml";
const KEY: &str = "optimize_every_days";
const DEFAULT_DAYS: u16 = 30;

pub(crate) fn optimize_every_days(store: &Store) -> Result<u16, Error> {
	let Some(text) = store.read_text(LEARN_FILE)? else {
		return Ok(DEFAULT_DAYS);
	};
	let document: DocumentMut = text.parse().map_err(|error| parse_error(&error))?;
	document.get(KEY).map_or(Ok(DEFAULT_DAYS), |item| {
		item.as_integer()
			.and_then(|days| u16::try_from(days).ok())
			.ok_or_else(|| {
				parse_error(&format!(
					"{KEY}: not a whole number of days from 0 to {}",
					u16::MAX
				))
			})
	})
}

fn parse_error(message: &impl ToString) -> Error {
	Error::Parse {
		file: LEARN_FILE.to_owned(),
		message: message.to_string(),
	}
}
