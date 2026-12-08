extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{CardInfo, NoteInfo};
use jiff::ZonedDateTime;

use crate::error::Error;
use crate::fresh_modified::fresh_modified;
use crate::load::Loaded;
use crate::mastered_step::settle_mastered;
use crate::progress::{CardProgress, card_progress};
use crate::progress_file::write_progress;
use crate::repo_progress::{locate, progress_path};
use crate::state::State;
use crate::step::Context;

#[derive(Clone, Debug)]
pub(crate) struct Outcome {
	pub card_list: Vec<CardInfo>,
	pub mastered: bool,
	pub modified: Option<i64>,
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
		.filter_map(|loaded| note_map.get(&loaded.view.id).map(|note| (loaded, note)))
		.map(|(loaded, note)| {
			let id = &loaded.view.id;
			let was_mastered = previous.note.get(id).is_some_and(|seen| seen.mastered);
			review_one(context, loaded, note, was_mastered, now)
				.map(|outcome| (id.clone(), outcome))
		})
		.collect()
}

fn review_one(
	context: &Context<'_>,
	loaded: &Loaded,
	note: &NoteInfo,
	was_mastered: bool,
	now: &ZonedDateTime,
) -> Result<Outcome, Error> {
	let path = progress_path(&loaded.view.id);
	let text = loaded.progress.text.as_deref();
	let settled = settle_mastered(
		context.collection,
		note,
		loaded.progress.mastered,
		was_mastered,
		now.date(),
	)?;
	let card_list = context.collection.cards_info(&note.card_list)?;
	let progress = card_progress_map(context, note, &card_list, now)?;
	let written = write_progress(text, &progress, settled.date, context.subject.card_list())
		.map_err(|error| locate(error, &path))?;
	if written != text.unwrap_or_default() {
		context.store.write(&path, written.as_bytes())?;
	}
	Ok(Outcome {
		card_list,
		mastered: settled.mastered,
		modified: settled
			.touched
			.then(|| fresh_modified(context.collection, note.note_id))
			.transpose()?,
	})
}

fn card_progress_map(
	context: &Context<'_>,
	note: &NoteInfo,
	card_list: &[CardInfo],
	now: &ZonedDateTime,
) -> Result<BTreeMap<&'static str, CardProgress>, Error> {
	let review_map = context.collection.reviews_of_cards(&note.card_list)?;
	Ok(context
		.subject
		.card_list()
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
