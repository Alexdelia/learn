use core::iter::once;

use anki::NoteInfo;
use html_text::{field_text, trim_newline};
use item::{Picture, TextField, write_text};
use subject::Error;

use crate::item::parse_item;

struct Pulled<'item> {
	field: TextField,
	keep_when_empty: bool,
	repo_text: &'item str,
}

pub(crate) fn pull(item_text: &str, note: &NoteInfo) -> Result<String, Error> {
	let item = parse_item(item_text)?;
	let hook = Pulled {
		field: TextField::Hook,
		keep_when_empty: false,
		repo_text: item.hook.as_deref().unwrap_or_default(),
	};
	once(hook)
		.chain(item.picture_list.iter().map(caption_of))
		.try_fold(item_text.to_owned(), |text, pulled| {
			pull_field(text, &pulled, note)
		})
}

fn caption_of(picture: &Picture) -> Pulled<'_> {
	Pulled {
		field: TextField::Caption(picture.slot),
		keep_when_empty: true,
		repo_text: &picture.caption,
	}
}

fn pull_field(text: String, pulled: &Pulled<'_>, note: &NoteInfo) -> Result<String, Error> {
	let Some(html) = note.field.get(&pulled.field.note_name()) else {
		return Ok(text);
	};
	let value = field_text(html);
	if (value.is_empty() && pulled.keep_when_empty) || trim_newline(pulled.repo_text) == value {
		return Ok(text);
	}
	write_text(&text, pulled.field, &value).map_err(Error::from)
}
