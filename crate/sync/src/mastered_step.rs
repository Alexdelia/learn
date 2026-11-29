use anki::{Collection, NoteInfo};
use jiff::civil::Date;

use crate::error::Error;
use crate::mastered::{Mastered, reconcile};
use crate::tag::{MASTERED, has_tag};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Settled {
	pub date: Option<Date>,
	pub mastered: bool,
	pub touched: bool,
}

pub(crate) fn settle_mastered(
	collection: &dyn Collection,
	note: &NoteInfo,
	repo_date: Option<Date>,
	was_mastered: bool,
	today: Date,
) -> Result<Settled, Error> {
	let action = reconcile(repo_date, has_tag(&note.tag_list, MASTERED), was_mastered);
	let note_list = [note.note_id];
	match action {
		Mastered::AddTag => collection.add_tags(&note_list, MASTERED)?,
		Mastered::RemoveTag => collection.remove_tags(&note_list, MASTERED)?,
		Mastered::Nothing | Mastered::WriteDate => {}
	}
	let (date, mastered) = match action {
		Mastered::WriteDate => (Some(today), true),
		Mastered::RemoveTag => (None, false),
		Mastered::AddTag | Mastered::Nothing => (repo_date, repo_date.is_some()),
	};
	Ok(Settled {
		date,
		mastered,
		touched: matches!(action, Mastered::AddTag | Mastered::RemoveTag),
	})
}
