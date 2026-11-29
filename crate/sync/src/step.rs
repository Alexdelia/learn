extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Collection, NewNote, NoteInfo};
use item::Store;
use rank::RankFile;

use crate::decision::{Decision, decide};
use crate::emptied_slot::emptied_slot_list;
use crate::error::Error;
use crate::fresh_modified::fresh_modified;
use crate::load::Loaded;
use crate::model::MODEL_NAME;
use crate::note::fields;
use crate::pull::pull;
use crate::push::push_media;
use crate::rank_label::rank_label;
use crate::report::Report;
use crate::state::Seen;
use crate::tag::{has_tag, is_item_tag};

pub(crate) const DECK: &str = "learn::chemistry";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Applied {
	Reread(u64),
	Unchanged(i64),
}

#[derive(Clone, Copy)]
pub(crate) struct Context<'context> {
	pub collection: &'context dyn Collection,
	pub rank: Option<&'context RankFile>,
	pub store: &'context Store,
}

pub(crate) fn apply(
	context: &Context<'_>,
	loaded: &Loaded,
	note: Option<&NoteInfo>,
	seen: Option<&Seen>,
	report: &mut Report,
) -> Result<i64, Error> {
	let field = fields(
		&loaded.item,
		&loaded.entry,
		&rank_label(context.rank, &loaded.item),
	);
	let applied = match (note, decide(&field, note, seen, &loaded.item.tags)) {
		(None, decision) => create(context, loaded, field, decision, report),
		(Some(found), Decision::Push) => push(context, loaded, found, &field, report),
		(Some(found), Decision::Same) => keep(context, loaded, found),
		(Some(found), _) => write_pulled(context, loaded, found, report),
	}?;
	match applied {
		Applied::Reread(found) => fresh_modified(context.collection, found),
		Applied::Unchanged(kept) => Ok(kept),
	}
}

fn create(
	context: &Context<'_>,
	loaded: &Loaded,
	field: BTreeMap<String, String>,
	decision: Decision,
	report: &mut Report,
) -> Result<Applied, Error> {
	let created = context.collection.add_note(&NewNote {
		deck: DECK.to_owned(),
		field,
		model: MODEL_NAME.to_owned(),
		tag_list: loaded
			.item
			.tags
			.iter()
			.filter(|tag| is_item_tag(tag))
			.cloned()
			.collect(),
	})?;
	push_media(context.collection, context.store, &loaded.item)?;
	let group = if matches!(decision, Decision::Create { recreated: true }) {
		&mut report.recreated
	} else {
		&mut report.created
	};
	group.push(loaded.item.id.clone());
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
	push_media(context.collection, context.store, &loaded.item)?;
	report.pushed.push(loaded.item.id.clone());
	report.emptied.extend(
		emptied_slot_list(found, field)
			.into_iter()
			.map(|slot| (loaded.item.id.clone(), slot)),
	);
	Ok(Applied::Reread(found.note_id))
}

fn keep(context: &Context<'_>, loaded: &Loaded, found: &NoteInfo) -> Result<Applied, Error> {
	push_media(context.collection, context.store, &loaded.item)?;
	Ok(Applied::Unchanged(found.modified))
}

fn write_pulled(
	context: &Context<'_>,
	loaded: &Loaded,
	found: &NoteInfo,
	report: &mut Report,
) -> Result<Applied, Error> {
	let changed =
		pull(&loaded.text, found).and_then(|text| write_if_changed(context, loaded, &text))?;
	if changed {
		report.pulled.push(loaded.item.id.clone());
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
	if text == loaded.text {
		return Ok(false);
	}
	context.store.write_item_text(&loaded.item.id, text)?;
	Ok(true)
}

fn missing_tag_list<'loaded>(loaded: &'loaded Loaded, found: &NoteInfo) -> Vec<&'loaded String> {
	loaded
		.item
		.tags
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
