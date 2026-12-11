use core::iter;

use crate::error::Error;
use crate::index::parse_index;

pub fn remove_index_entry(text: &str, id: &str) -> Result<String, Error> {
	let _parsed = parse_index(text)?;
	let mut line_list = text.split_inclusive('\n');
	let header = line_list.next().unwrap_or_default();
	Ok(iter::once(header)
		.chain(line_list.filter(|line| line.split('\t').next() != Some(id)))
		.collect())
}
