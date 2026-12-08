use store::{RootEntry, RootEntryKind, Store};

use crate::error::Error;

const NOT_KEBAB: &str = "id is not kebab-case (a-z, 0-9, words joined by single -)";

pub(crate) fn id_problem(store: &Store, id: &str) -> Result<Option<String>, Error> {
	if id.is_empty() {
		return Ok(Some("no id".to_owned()));
	}
	if !is_kebab_case(id) {
		return Ok(Some(NOT_KEBAB.to_owned()));
	}
	Ok(store
		.root_entry_list()?
		.iter()
		.find(|entry| entry.name.to_lowercase() == id)
		.map(clash_reason))
}

fn clash_reason(entry: &RootEntry) -> String {
	let name = &entry.name;
	match entry.kind {
		RootEntryKind::File => format!("file {name} already exists"),
		RootEntryKind::Folder => format!(
			"folder {name} already exists without item.toml; if a failed adoption left it, delete it to retry"
		),
		RootEntryKind::Item => format!("folder {name} already exists"),
	}
}

fn is_kebab_case(id: &str) -> bool {
	id.split('-').all(|word| {
		!word.is_empty()
			&& word
				.chars()
				.all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit())
	})
}
