extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Collection, NewNote, NoteInfo};
use store::Store;
use subject::{Subject, SubjectName};

use crate::decision::{Decision, decide};
use crate::error::Error;
use crate::fresh_modified::fresh_modified;
use crate::item_outcome::ItemOutcome;
use crate::load::Loaded;
use crate::push::push_media;
use crate::report::Report;
use crate::state::Seen;
use crate::tag::{has_tag, is_item_tag};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Applied {
	Removed,
	Reread(u64),
	Unchanged(i64),
}

#[derive(Clone, Copy)]
pub(crate) struct Context<'context> {
	pub collection: &'context dyn Collection,
	pub name: SubjectName,
	pub store: &'context Store,
	pub subject: &'context dyn Subject,
}

pub(crate) fn apply(
	context: &Context<'_>,
	loaded: &Loaded,
	note: Option<&NoteInfo>,
	seen: Option<&Seen>,
	report: &mut Report,
) -> Result<ItemOutcome, Error> {
	let field = &loaded.view.field;
	let decision = decide(
		field,
		note,
		seen,
		&loaded.view.tag_list,
		&context.subject.text_field_list(),
	);
	let applied = match decision {
		Decision::Create => create(context, loaded, field.clone(), report),
		Decision::Delete => remove(context, loaded, report),
		Decision::Pull(found) => write_pulled(context, loaded, found, report),
		Decision::Push(found) => push(context, loaded, found, field, report),
		Decision::Same(found) => keep(context, loaded, found),
	}?;
	match applied {
		Applied::Reread(found) => {
			fresh_modified(context.collection, found).map(ItemOutcome::Recorded)
		}
		Applied::Removed => Ok(ItemOutcome::Removed),
		Applied::Unchanged(kept) => Ok(ItemOutcome::Recorded(kept)),
	}
}

fn remove(context: &Context<'_>, loaded: &Loaded, report: &mut Report) -> Result<Applied, Error> {
	context.subject.remove(context.store, &loaded.view.id)?;
	report.deleted_in_repo.push(loaded.view.id.clone());
	Ok(Applied::Removed)
}

fn create(
	context: &Context<'_>,
	loaded: &Loaded,
	field: BTreeMap<String, String>,
	report: &mut Report,
) -> Result<Applied, Error> {
	let created = context.collection.add_note(&NewNote {
		deck: context.name.deck.to_owned(),
		field,
		model: context.name.model.to_owned(),
		tag_list: loaded
			.view
			.tag_list
			.iter()
			.filter(|tag| is_item_tag(tag))
			.cloned()
			.collect(),
	})?;
	push_media(context.collection, context.store, &loaded.view.media_list)?;
	report.created.push(loaded.view.id.clone());
	Ok(Applied::Reread(created))
}

fn push(
	context: &Context<'_>,
	loaded: &Loaded,
	found: &NoteInfo,
	field: &BTreeMap<String, String>,
	report: &mut Report,
) -> Result<Applied, Error> {
	context
		.collection
		.update_note_fields(found.note_id, field)?;
	add_missing_tags(context, loaded, found)?;
	push_media(context.collection, context.store, &loaded.view.media_list)?;
	report.pushed.push(loaded.view.id.clone());
	Ok(Applied::Reread(found.note_id))
}

fn keep(context: &Context<'_>, loaded: &Loaded, found: &NoteInfo) -> Result<Applied, Error> {
	push_media(context.collection, context.store, &loaded.view.media_list)?;
	Ok(Applied::Unchanged(found.modified))
}

fn write_pulled(
	context: &Context<'_>,
	loaded: &Loaded,
	found: &NoteInfo,
	report: &mut Report,
) -> Result<Applied, Error> {
	let changed = context
		.subject
		.pull(&loaded.view.text, found)
		.map_err(Error::from)
		.and_then(|text| write_if_changed(context, loaded, &text))?;
	if changed {
		report.pulled.push(loaded.view.id.clone());
	}
	let tagged = missing_tag_list(loaded, found).is_empty();
	add_missing_tags(context, loaded, found)?;
	Ok(if tagged {
		Applied::Unchanged(found.modified)
	} else {
		Applied::Reread(found.note_id)
	})
}

fn write_if_changed(context: &Context<'_>, loaded: &Loaded, text: &str) -> Result<bool, Error> {
	if text == loaded.view.text {
		return Ok(false);
	}
	context.store.write_item_text(&loaded.view.id, text)?;
	Ok(true)
}

fn missing_tag_list<'loaded>(loaded: &'loaded Loaded, found: &NoteInfo) -> Vec<&'loaded String> {
	loaded
		.view
		.tag_list
		.iter()
		.filter(|tag| is_item_tag(tag) && !has_tag(&found.tag_list, tag))
		.collect()
}

fn add_missing_tags(context: &Context<'_>, loaded: &Loaded, found: &NoteInfo) -> Result<(), Error> {
	for tag in missing_tag_list(loaded, found) {
		context.collection.add_tags(&[found.note_id], tag)?;
	}
	Ok(())
}
