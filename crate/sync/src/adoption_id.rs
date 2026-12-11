use store::{RootEntry, RootEntryKind, Store};

use crate::error::Error;

pub(crate) fn id_problem(
	store: &Store,
	separator: char,
	id: &str,
) -> Result<Option<String>, Error> {
	if id.is_empty() {
		return Ok(Some("no id".to_owned()));
	}
	if !is_word_list(id, separator) {
		return Ok(Some(style_reason(separator)));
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

fn style_reason(separator: char) -> String {
	let style = if separator == '_' {
		"snake_case"
	} else {
		"kebab-case"
	};
	format!("id is not {style} (a-z, 0-9, words joined by single {separator})")
}

fn is_word_list(id: &str, separator: char) -> bool {
	id.split(separator).all(|word| {
		!word.is_empty()
			&& word
				.chars()
				.all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit())
	})
}
