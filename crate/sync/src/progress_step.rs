extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{CardInfo, Flag, NoteInfo};
use jiff::ZonedDateTime;

use crate::error::Error;
use crate::flag_step::settle_flag;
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
	pub flag: BTreeMap<String, Flag>,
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
			let seen = previous.note.get(id);
			let was_mastered = seen.is_some_and(|found| found.mastered);
			let seen_flag = seen.map_or_default(|found| found.flag.clone());
			review_one(context, loaded, note, was_mastered, &seen_flag, now)
				.map(|outcome| (id.clone(), outcome))
		})
		.collect()
}

fn review_one(
	context: &Context<'_>,
	loaded: &Loaded,
	note: &NoteInfo,
	was_mastered: bool,
	seen_flag: &BTreeMap<String, Flag>,
	now: &ZonedDateTime,
) -> Result<Outcome, Error> {
	let path = progress_path(&loaded.view.id);
	let text = loaded.progress.text.as_deref();
	let card_name_list = context.subject.card_list();
	let settled = settle_mastered(
		context.collection,
		note,
		loaded.progress.mastered,
		was_mastered,
		now.date(),
	)?;
	let card_list = context.collection.cards_info(&note.card_list)?;
	let flag = settle_flag(
		context.collection,
		&card_list,
		card_name_list,
		&loaded.progress.flag,
		seen_flag,
	)?;
	let progress = card_progress_map(context, note, &card_list, &flag, now)?;
	let written = write_progress(text, &progress, settled.date, card_name_list)
		.map_err(|error| locate(error, &path))?;
	if written != text.unwrap_or_default() {
		context.store.write(&path, written.as_bytes())?;
	}
	Ok(Outcome {
		card_list,
		flag,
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
	flag: &BTreeMap<String, Flag>,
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
				let written = flag.get(*name).copied();
				(
					*name,
					card_progress(card, written, review_list, now.time_zone()),
				)
			})
		})
		.collect())
}
