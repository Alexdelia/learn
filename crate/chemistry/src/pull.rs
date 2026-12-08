use anki::NoteInfo;
use html_text::{field_text, trim_newline};
use item::{Item, TextField, parse_item, write_text};
use subject::Error;

use crate::subject_error::subject_error;

pub(crate) fn pull(item_text: &str, note: &NoteInfo) -> Result<String, Error> {
	let item = parse_item(item_text).map_err(subject_error)?;
	TextField::ALL
		.iter()
		.filter(|field| has_slot(&item, **field))
		.try_fold(item_text.to_owned(), |text, field| {
			pull_field(text, &item, *field, note)
		})
}

fn has_slot(item: &Item, field: TextField) -> bool {
	!matches!(field, TextField::Caption(slot) if item.picture(slot).is_none())
}

fn pull_field(
	text: String,
	item: &Item,
	field: TextField,
	note: &NoteInfo,
) -> Result<String, Error> {
	let Some(html) = note.field.get(&field.note_name()) else {
		return Ok(text);
	};
	let value = field_text(html);
	let emptied_required = value.is_empty() && field.required();
	if emptied_required || trim_newline(item.text(field).unwrap_or_default()) == value {
		return Ok(text);
	}
	write_text(&text, field, &value).map_err(subject_error)
}
