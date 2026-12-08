extern crate alloc;

use alloc::collections::BTreeMap;

use item::{
	Entry, INDEX_FILE, NoteItem, NotePicture, append_index_entry, index_text, item_from_note,
	parse_index,
};
use store::Store;
use subject::{AdoptedMedia, Adoption, Error, FileWrite};

use crate::subject_error::subject_error;

pub(crate) fn adopt(
	store: &Store,
	field: &BTreeMap<String, String>,
) -> Result<Result<Adoption, String>, Error> {
	let current_index = index_text(store)?;
	let index = parse_index(&current_index).map_err(subject_error)?;
	let parsed = item_from_note(field).and_then(|note_item| {
		next_index_text(&current_index, &index, &note_item.entry)
			.map(|index_text| adoption_of(field, note_item, index_text))
	});
	Ok(parsed.map_err(|error| error.to_string()))
}

fn adoption_of(
	field: &BTreeMap<String, String>,
	note_item: NoteItem,
	index_text: Option<String>,
) -> Adoption {
	let id = field.get("id").map_or("", String::as_str);
	Adoption {
		id: id.to_owned(),
		index_write: index_text.map(|text| FileWrite {
			path: INDEX_FILE.to_owned(),
			text,
		}),
		media_list: note_item
			.picture_list
			.iter()
			.map(|picture| adopted_media(id, picture))
			.collect(),
		text: note_item.text,
	}
}

fn adopted_media(id: &str, picture: &NotePicture) -> AdoptedMedia {
	AdoptedMedia {
		anki_name: picture.source.clone(),
		label: format!("picture {}", picture.slot),
		path: format!("{id}/{}", picture.file),
	}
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
