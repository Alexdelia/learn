use anki::NoteInfo;
use html_text::{field_text, trim_newline};
use item::{Picture, TextField, write_text};
use subject::Error;

use crate::item::parse_item;
use crate::plain_kind::is_plain;

struct Pulled<'item> {
	field: TextField,
	repo_text: &'item str,
}

pub(crate) fn pull(item_text: &str, note: &NoteInfo) -> Result<String, Error> {
	let item = parse_item(item_text)?;
	item.picture_list
		.iter()
		.filter(|picture| !is_plain(picture.kind))
		.flat_map(|picture| [caption_of(picture), description_of(picture)])
		.try_fold(item_text.to_owned(), |text, pulled| {
			pull_field(text, &pulled, note)
		})
}

fn caption_of(picture: &Picture) -> Pulled<'_> {
	Pulled {
		field: TextField::Caption(picture.slot),
		repo_text: &picture.caption,
	}
}

fn description_of(picture: &Picture) -> Pulled<'_> {
	Pulled {
		field: TextField::Description(picture.slot),
		repo_text: &picture.description,
	}
}

fn pull_field(text: String, pulled: &Pulled<'_>, note: &NoteInfo) -> Result<String, Error> {
	let Some(html) = note.field.get(&pulled.field.note_name()) else {
		return Ok(text);
	};
	let value = field_text(html);
	if value.is_empty() || trim_newline(pulled.repo_text) == value {
		return Ok(text);
	}
	write_text(&text, pulled.field, &value).map_err(Error::from)
}
