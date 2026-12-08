use crate::error::Error;
use crate::index::{Entry, HEADER, parse_index};
use crate::index_file::INDEX_FILE;

pub fn append_index_entry(text: &str, entry: &Entry) -> Result<String, Error> {
	let _parsed = parse_index(text)?;
	let rendered =
		tsv::render(&HEADER, &[row(entry)]).map_err(|error| Error::parse(INDEX_FILE, &error))?;
	let (_, row_line) = rendered.split_once('\n').unwrap_or_default();
	let separator = if text.ends_with('\n') { "" } else { "\n" };
	Ok(format!("{text}{separator}{row_line}"))
}

fn row(entry: &Entry) -> Vec<String> {
	vec![
		entry.id.clone(),
		entry.kind.to_string(),
		entry.name.clone(),
		entry.symbol.clone().unwrap_or_default(),
		entry.number.map_or_default(|number| number.to_string()),
		entry.wikipedia.clone(),
	]
}
