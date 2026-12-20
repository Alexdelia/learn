use store::Store;

use crate::error::Error;
use crate::learn_file::{learn_document, parse_error};

const KEY: &str = "optimize_every_days";
const DEFAULT_DAYS: u16 = 30;

pub(crate) fn optimize_every_days(store: &Store) -> Result<u16, Error> {
	let Some(document) = learn_document(store)? else {
		return Ok(DEFAULT_DAYS);
	};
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
