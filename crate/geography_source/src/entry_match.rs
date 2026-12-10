use crate::entry_id::entry_id;
use crate::error::Error;
use crate::row_label::row_label;
use crate::wikidata_row::WikidataRow;

pub(crate) struct ExistingEntry {
	pub alpha_2: Option<String>,
	pub id: String,
}

pub(crate) fn entry_match(
	existing_list: &[ExistingEntry],
	row_list: &[WikidataRow],
) -> Result<Vec<String>, Error> {
	let mut id_list: Vec<String> = Vec::new();
	for row in row_list {
		let id = matched_id(existing_list, row);
		if id_list.contains(&id) {
			return Err(Error::DuplicateEntry(id));
		}
		id_list.push(id);
	}
	Ok(id_list)
}

fn matched_id(existing_list: &[ExistingEntry], row: &WikidataRow) -> String {
	let label_id = entry_id(row_label(row));
	existing_list
		.iter()
		.find(|existing| existing.alpha_2.as_deref() == Some(row.alpha_2.as_str()))
		.or_else(|| {
			existing_list
				.iter()
				.find(|existing| existing.id == label_id)
		})
		.map_or(label_id, |existing| existing.id.clone())
}
