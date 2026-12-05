extern crate alloc;

use alloc::collections::BTreeMap;
use core::iter;

use anki::{Collection, NoteInfo};
use item::{
	Entry, NoteItem, NotePicture, RootEntry, RootEntryKind, Store, append_index_entry,
	item_from_note, parse_index,
};

use crate::error::Error;
use crate::fresh_modified::fresh_modified;
use crate::note_key::note_key;
use crate::report::{NotAdded, Report};
use crate::state::{Seen, State};

const NOT_KEBAB: &str = "id is not kebab-case (a-z, 0-9, words joined by single -)";
const REMOVED: &str = "removed from repo; delete the note in Anki or restore the item";

struct Media {
	bytes: Vec<u8>,
	path: String,
}

struct Parsed {
	index_text: Option<String>,
	note_item: NoteItem,
}

struct Adoption {
	id: String,
	index_text: Option<String>,
	media_list: Vec<Media>,
	text: String,
}

pub(crate) fn adopt_all(
	collection: &dyn Collection,
	store: &Store,
	note_list: &[&NoteInfo],
	previous: &State,
	report: &mut Report,
) -> Result<BTreeMap<String, Seen>, Error> {
	let mut recorded = BTreeMap::new();
	for note in note_list {
		let id = note_key(note);
		if let Some(seen) = previous.note.get(&id) {
			recorded.extend([(id.clone(), *seen)]);
			report.not_added.push(NotAdded {
				id,
				reason: REMOVED.to_owned(),
			});
			continue;
		}
		match prepare(collection, store, note)? {
			Ok(adoption) => {
				recorded.extend([(id.clone(), adopt(collection, store, note, &adoption)?)]);
				report.adopted.push(id);
			}
			Err(reason) => report.not_added.push(NotAdded { id, reason }),
		}
	}
	Ok(recorded)
}

fn adopt(
	collection: &dyn Collection,
	store: &Store,
	note: &NoteInfo,
	adoption: &Adoption,
) -> Result<Seen, Error> {
	let media_write = adoption
		.media_list
		.iter()
		.map(|media| store.write(&media.path, &media.bytes));
	let index_write = adoption
		.index_text
		.iter()
		.map(|text| store.write_index_text(text));
	let item_write = iter::once_with(|| store.write_item_text(&adoption.id, &adoption.text));
	media_write
		.chain(index_write)
		.chain(item_write)
		.collect::<Result<(), _>>()?;
	Ok(Seen {
		mastered: false,
		modified: fresh_modified(collection, note.note_id)?,
	})
}

fn prepare(
	collection: &dyn Collection,
	store: &Store,
	note: &NoteInfo,
) -> Result<Result<Adoption, String>, Error> {
	let id = note.field.get("id").map_or("", String::as_str);
	if let Some(reason) = id_problem(store, id)? {
		return Ok(Err(reason));
	}
	let parsed = match parse_note(store, note)? {
		Ok(found) => found,
		Err(reason) => return Ok(Err(reason)),
	};
	let media = fetch_media(collection, id, &parsed.note_item.picture_list)?;
	Ok(media.map(|media_list| Adoption {
		id: id.to_owned(),
		index_text: parsed.index_text,
		media_list,
		text: parsed.note_item.text,
	}))
}

fn id_problem(store: &Store, id: &str) -> Result<Option<String>, Error> {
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

fn parse_note(store: &Store, note: &NoteInfo) -> Result<Result<Parsed, String>, Error> {
	let current_index = store.index_text()?;
	let index = parse_index(&current_index)?;
	let parsed = item_from_note(&note.field).and_then(|note_item| {
		next_index_text(&current_index, &index, &note_item.entry).map(|index_text| Parsed {
			index_text,
			note_item,
		})
	});
	Ok(parsed.map_err(|error| error.to_string()))
}

fn next_index_text(
	index_text: &str,
	index: &[Entry],
	entry: &Entry,
) -> Result<Option<String>, item::Error> {
	if index.iter().any(|found| found.id == entry.id) {
		Ok(None)
	} else {
		append_index_entry(index_text, entry).map(Some)
	}
}

fn fetch_media(
	collection: &dyn Collection,
	id: &str,
	picture_list: &[NotePicture],
) -> Result<Result<Vec<Media>, String>, Error> {
	let mut media_list = Vec::new();
	for picture in picture_list {
		match collection.retrieve_media_file(&picture.source)? {
			Some(bytes) => media_list.push(Media {
				bytes,
				path: format!("{id}/{}", picture.file),
			}),
			None => return Ok(Err(missing_media(picture))),
		}
	}
	Ok(Ok(media_list))
}

fn missing_media(picture: &NotePicture) -> String {
	format!(
		"picture {} file {} is missing in Anki",
		picture.slot, picture.source
	)
}
