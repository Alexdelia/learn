extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Error, NewNote, NoteInfo};

use crate::query::Query;
use crate::state::State;
use crate::state::card::attach_cards;
use crate::state::sequence::{next_id, tick};

pub(crate) fn add_note(state: &mut State, new: &NewNote) -> Result<u64, Error> {
	if !state.deck_set.contains(&new.deck) {
		return Err(Error::Anki(format!("deck was not found: {}", new.deck)));
	}
	if !state.model_map.contains_key(&new.model) {
		return Err(Error::Anki(format!("model was not found: {}", new.model)));
	}
	let id = next_id(state);
	let mut info = NoteInfo {
		card_list: Vec::new(),
		field: new.field.clone(),
		model_name: new.model.clone(),
		modified: 0,
		note_id: id,
		tag_list: new.tag_list.clone(),
	};
	info.modified = tick(state);
	attach_cards(state, &mut info);
	state.note_map.extend([(id, info)]);
	state.deck_of.extend([(id, new.deck.clone())]);
	Ok(id)
}

pub(crate) fn add_tags(state: &mut State, note_list: &[u64], tag: &str) {
	for note in note_list {
		if let Some(info) = state.note_map.get_mut(note)
			&& !info.tag_list.iter().any(|existing| existing == tag)
		{
			info.tag_list.push(tag.to_owned());
		}
		touch(state, *note);
	}
}

pub(crate) fn delete_notes(state: &mut State, note_list: &[u64]) {
	for note in note_list {
		let _removed = state.note_map.remove(note);
		let _deck = state.deck_of.remove(note);
	}
	let gone_list: Vec<u64> = state
		.card_map
		.values()
		.filter(|card| note_list.contains(&card.note_id))
		.map(|card| card.card_id)
		.collect();
	for card in gone_list {
		let _card = state.card_map.remove(&card);
		let _position = state.position_map.remove(&card);
	}
}

pub(crate) fn find_notes(state: &State, query: &str) -> Result<Vec<u64>, Error> {
	let parsed = Query::parse(query)?;
	Ok(state
		.note_map
		.values()
		.filter(|note| {
			let deck = state.deck_of.get(&note.note_id).map_or("", String::as_str);
			parsed.matches(note, deck)
		})
		.map(|note| note.note_id)
		.collect())
}

pub(crate) fn remove_tags(state: &mut State, note_list: &[u64], tag: &str) {
	for note in note_list {
		if let Some(info) = state.note_map.get_mut(note) {
			info.tag_list.retain(|existing| existing != tag);
		}
		touch(state, *note);
	}
}

fn touch(state: &mut State, note: u64) {
	let modified = tick(state);
	if let Some(info) = state.note_map.get_mut(&note) {
		info.modified = modified;
	}
}

pub(crate) fn update_fields(
	state: &mut State,
	note: u64,
	field: &BTreeMap<String, String>,
) -> Result<(), Error> {
	let mut info = state
		.note_map
		.remove(&note)
		.ok_or_else(|| Error::Anki(format!("note was not found: {note}")))?;
	info.field.extend(
		field
			.iter()
			.map(|(key, value)| (key.clone(), value.clone())),
	);
	info.modified = tick(state);
	attach_cards(state, &mut info);
	state.note_map.extend([(note, info)]);
	Ok(())
}
