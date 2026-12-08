use store::Store;

use crate::error::Error;

const SLOT_MARKER: &str = "@slot@";

pub(crate) fn expand(store: &Store, text: &str, slot: Option<u8>) -> Result<String, Error> {
	let included = text
		.split('\n')
		.map(|line| expand_line(store, line))
		.collect::<Result<Vec<String>, Error>>()?
		.join("\n");
	let slot_text = slot.map_or_else(|| SLOT_MARKER.to_owned(), |number| number.to_string());
	Ok(included.replace(SLOT_MARKER, &slot_text))
}

fn expand_line(store: &Store, line: &str) -> Result<String, Error> {
	match include_name(line) {
		Some(name) => Ok(read(store, &format!("{name}.html"))?
			.trim_end_matches('\n')
			.to_owned()),
		None => Ok(line.to_owned()),
	}
}

fn include_name(line: &str) -> Option<&str> {
	line.strip_prefix('@')
		.and_then(|rest| rest.strip_suffix('@'))
		.filter(|name| !name.is_empty() && name.chars().all(is_name_char))
}

const fn is_name_char(character: char) -> bool {
	character.is_ascii_lowercase() || character == '_'
}

pub(crate) fn read(store: &Store, file: &str) -> Result<String, Error> {
	let path = format!("card/{file}");
	store.read_text(&path)?.ok_or(Error::MissingFile(path))
}
