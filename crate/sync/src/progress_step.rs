extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{CardInfo, NoteInfo};
use jiff::ZonedDateTime;

use crate::error::Error;
use crate::load::Loaded;
use crate::mastered_step::settle_mastered;
use crate::progress::{CardProgress, card_progress};
use crate::progress_file::{CARD_NAME, read_mastered, write_progress};
use crate::state::State;
use crate::step::Context;

#[derive(Clone, Debug)]
pub(crate) struct Outcome {
	pub card_list: Vec<CardInfo>,
	pub mastered: bool,
	pub note_id: u64,
	pub touched: bool,
}

pub(crate) fn review_all(
	context: &Context<'_>,
	loaded_list: &[Loaded],
	note_map: &BTreeMap<String, NoteInfo>,
	previous: &State,
	now: &ZonedDateTime,
) -> Result<BTreeMap<String, Outcome>, Error> {
	loaded_list
		.iter()
		.filter_map(|loaded| note_map.get(&loaded.item.id).map(|note| (loaded, note)))
		.map(|(loaded, note)| {
			let id = &loaded.item.id;
			let was_mastered = previous.note.get(id).is_some_and(|seen| seen.mastered);
			review_one(context, id, note, was_mastered, now).map(|outcome| (id.clone(), outcome))
		})
		.collect()
}

fn review_one(
	context: &Context<'_>,
	id: &str,
	note: &NoteInfo,
	was_mastered: bool,
	now: &ZonedDateTime,
) -> Result<Outcome, Error> {
	let path = format!("{id}/progress.toml");
	let text = context
		.store
		.read(&path)?
		.map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
	let repo_date = read_mastered(text.as_deref()).map_err(|error| locate(error, &path))?;
	let settled = settle_mastered(
		context.collection,
		note,
		repo_date,
		was_mastered,
		now.date(),
	)?;
	let card_list = context.collection.cards_info(&note.card_list)?;
	let progress = card_progress_map(context, note, &card_list, now)?;
	let written = write_progress(text.as_deref(), &progress, settled.date)
		.map_err(|error| locate(error, &path))?;
	if written != text.unwrap_or_default() {
		context.store.write(&path, written.as_bytes())?;
	}
	Ok(Outcome {
		card_list,
		mastered: settled.mastered,
		note_id: note.note_id,
		touched: settled.touched,
	})
}

fn card_progress_map(
	context: &Context<'_>,
	note: &NoteInfo,
	card_list: &[CardInfo],
	now: &ZonedDateTime,
) -> Result<BTreeMap<&'static str, CardProgress>, Error> {
	let review_map = context.collection.reviews_of_cards(&note.card_list)?;
	Ok(CARD_NAME
		.iter()
		.zip(0_u32..)
		.filter_map(|(name, ord)| {
			card_list.iter().find(|card| card.ord == ord).map(|card| {
				let review_list = review_map.get(&card.card_id).map_or(&[][..], Vec::as_slice);
				(*name, card_progress(card, review_list, now.time_zone()))
			})
		})
		.collect())
}

pub(crate) fn locate(error: Error, path: &str) -> Error {
	let Error::Parse {
		file: _file,
		message,
	} = error
	else {
		return error;
	};
	Error::Parse {
		file: path.to_owned(),
		message,
	}
}
