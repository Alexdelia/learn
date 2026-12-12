extern crate alloc;

use alloc::collections::BTreeMap;
use core::iter;

use anki::{Collection, NoteInfo};
use store::Store;
use subject::{AdoptedMedia, FileWrite, Subject};

use crate::adoption_id::id_problem;
use crate::error::Error;
use crate::fresh_modified::fresh_modified;
use crate::load::Loaded;
use crate::note_key::note_key;
use crate::report::{Adopted, NotAdded, Report};
use crate::state::{Seen, State};
use crate::step::Context;

struct Media {
	bytes: Vec<u8>,
	path: String,
}

struct Prepared {
	hint: &'static str,
	id: String,
	index_write: Option<FileWrite>,
	media_list: Vec<Media>,
	text: String,
}

#[derive(Debug)]
pub(crate) struct UnknownNoteOutcome {
	pub outcome: Result<(), Error>,
	pub seen: BTreeMap<String, Seen>,
}

pub(crate) fn handle_unknown_note(
	context: &Context<'_>,
	note_map: &BTreeMap<String, NoteInfo>,
	loaded_list: &[Loaded],
	previous: &State,
	report: &mut Report,
) -> UnknownNoteOutcome {
	handle_note_list(
		context.subject,
		context.collection,
		context.store,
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

pub(crate) fn handle_note_list(
	subject: &dyn Subject,
	collection: &dyn Collection,
	store: &Store,
	note_list: &[&NoteInfo],
	previous: &State,
	report: &mut Report,
) -> UnknownNoteOutcome {
	let mut seen = previous_row_map(note_list, previous);
	let outcome = note_list.iter().try_for_each(|note| {
		handle_note(
			subject, collection, store, note, previous, report, &mut seen,
		)
	});
	UnknownNoteOutcome { outcome, seen }
}

fn handle_note(
	subject: &dyn Subject,
	collection: &dyn Collection,
	store: &Store,
	note: &NoteInfo,
	previous: &State,
	report: &mut Report,
	seen: &mut BTreeMap<String, Seen>,
) -> Result<(), Error> {
	let id = note_key(note);
	if previous.note.contains_key(&id) {
		return delete_removed(collection, note, id, report, seen);
	}
	match prepare(subject, collection, store, note)? {
		Ok(prepared) => {
			seen.extend([(id.clone(), adopt(collection, store, note, &prepared)?)]);
			report.adopted.push(Adopted {
				hint: prepared.hint,
				id,
			});
		}
		Err(reason) => report.not_added.push(NotAdded { id, reason }),
	}
	Ok(())
}

fn delete_removed(
	collection: &dyn Collection,
	note: &NoteInfo,
	id: String,
	report: &mut Report,
	seen: &mut BTreeMap<String, Seen>,
) -> Result<(), Error> {
	collection.delete_notes(&[note.note_id])?;
	let _removed = seen.remove(&id);
	report.deleted_in_anki.push(id);
	Ok(())
}

fn previous_row_map(note_list: &[&NoteInfo], previous: &State) -> BTreeMap<String, Seen> {
	note_list
		.iter()
		.filter_map(|note| {
			let id = note_key(note);
			previous.note.get(&id).map(|found| (id, found.clone()))
		})
		.collect()
}

fn adopt(
	collection: &dyn Collection,
	store: &Store,
	note: &NoteInfo,
	prepared: &Prepared,
) -> Result<Seen, Error> {
	let media_write = prepared
		.media_list
		.iter()
		.map(|media| store.write(&media.path, &media.bytes));
	let index_write = prepared
		.index_write
		.iter()
		.map(|write| store.write(&write.path, write.text.as_bytes()));
	let item_write = iter::once_with(|| store.write_item_text(&prepared.id, &prepared.text));
	media_write
		.chain(index_write)
		.chain(item_write)
		.collect::<Result<(), _>>()?;
	Ok(Seen {
		flag: BTreeMap::new(),
		mastered: false,
		modified: fresh_modified(collection, note.note_id)?,
	})
}

fn prepare(
	subject: &dyn Subject,
	collection: &dyn Collection,
	store: &Store,
	note: &NoteInfo,
) -> Result<Result<Prepared, String>, Error> {
	let note_id = note.field.get("id").map_or("", String::as_str);
	if let Some(reason) = id_problem(store, subject.id_separator(), note_id)? {
		return Ok(Err(reason));
	}
	let adoption = match subject.adopt(store, &note.field)? {
		Ok(found) => found,
		Err(reason) => return Ok(Err(reason)),
	};
	let fetched = fetch_media(collection, &adoption.media_list)?;
	Ok(fetched.map(|fetched_list| Prepared {
		hint: adoption.hint,
		id: adoption.id,
		index_write: adoption.index_write,
		media_list: fetched_list,
		text: adoption.text,
	}))
}

fn fetch_media(
	collection: &dyn Collection,
	adopted_list: &[AdoptedMedia],
) -> Result<Result<Vec<Media>, String>, Error> {
	let mut media_list = Vec::new();
	for adopted in adopted_list {
		match collection.retrieve_media_file(&adopted.anki_name)? {
			Some(bytes) => media_list.push(Media {
				bytes,
				path: adopted.path.clone(),
			}),
			None => return Ok(Err(missing_media(adopted))),
		}
	}
	Ok(Ok(media_list))
}

fn missing_media(adopted: &AdoptedMedia) -> String {
	format!(
		"{} file {} is missing in Anki",
		adopted.label, adopted.anki_name
	)
}
