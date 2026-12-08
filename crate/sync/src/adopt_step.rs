extern crate alloc;

use alloc::collections::BTreeMap;
use core::iter;

use anki::{Collection, NoteInfo};
use item::{
	Entry, NoteItem, NotePicture, append_index_entry, index_text, item_from_note, parse_index,
	write_index_text,
};
use store::Store;

use crate::adoption_id::id_problem;
use crate::error::Error;
use crate::fresh_modified::fresh_modified;
use crate::load::Loaded;
use crate::note_key::note_key;
use crate::report::{NotAdded, Report};
use crate::run::World;
use crate::state::{Seen, State};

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

#[derive(Debug)]
pub(crate) struct Adopted {
	pub outcome: Result<(), Error>,
	pub seen: BTreeMap<String, Seen>,
}

pub(crate) fn adopt_unknown(
	world: &World<'_>,
	note_map: &BTreeMap<String, NoteInfo>,
	loaded_list: &[Loaded],
	previous: &State,
	report: &mut Report,
) -> Adopted {
	adopt_all(
		world.collection,
		world.store,
		&unknown_note_list(note_map, loaded_list),
		previous,
		report,
	)
}

fn unknown_note_list<'note>(
	note_map: &'note BTreeMap<String, NoteInfo>,
	loaded_list: &[Loaded],
) -> Vec<&'note NoteInfo> {
	note_map
		.iter()
		.filter(|&(id, _)| !loaded_list.iter().any(|loaded| loaded.view.id == *id))
		.map(|(_, note)| note)
		.collect()
}

pub(crate) fn adopt_all(
	collection: &dyn Collection,
	store: &Store,
	note_list: &[&NoteInfo],
	previous: &State,
	report: &mut Report,
) -> Adopted {
	let mut seen = BTreeMap::new();
	let outcome = note_list
		.iter()
		.try_for_each(|note| adopt_one(collection, store, note, previous, report, &mut seen));
	keep_previous_row(note_list, previous, &mut seen);
	Adopted { outcome, seen }
}

fn adopt_one(
	collection: &dyn Collection,
	store: &Store,
	note: &NoteInfo,
	previous: &State,
	report: &mut Report,
	seen: &mut BTreeMap<String, Seen>,
) -> Result<(), Error> {
	let id = note_key(note);
	if previous.note.contains_key(&id) {
		report.not_added.push(NotAdded {
			id,
			reason: REMOVED.to_owned(),
		});
		return Ok(());
	}
	match prepare(collection, store, note)? {
		Ok(adoption) => {
			seen.extend([(id.clone(), adopt(collection, store, note, &adoption)?)]);
			report.adopted.push(id);
		}
		Err(reason) => report.not_added.push(NotAdded { id, reason }),
	}
	Ok(())
}

fn keep_previous_row(note_list: &[&NoteInfo], previous: &State, seen: &mut BTreeMap<String, Seen>) {
	seen.extend(note_list.iter().filter_map(|note| {
		let id = note_key(note);
		previous.note.get(&id).map(|found| (id, *found))
	}));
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
		.map(|text| write_index_text(store, text));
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

fn parse_note(store: &Store, note: &NoteInfo) -> Result<Result<Parsed, String>, Error> {
	let current_index = index_text(store)?;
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
