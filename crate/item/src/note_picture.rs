extern crate alloc;

use alloc::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::Path;

use crate::error::Error;
use crate::picture::{SLOT_LIST, picture_file_prefix};
use crate::picture_extension::{JPEG_EXTENSION, JPG_EXTENSION};

const SOURCE_ATTRIBUTE: &str = "src=";
const QUOTE_LIST: [char; 2] = ['"', '\''];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NotePicture {
	pub file: String,
	pub slot: u8,
	pub source: String,
}

pub(crate) fn note_picture_list(
	field: &BTreeMap<String, String>,
) -> Result<Vec<NotePicture>, Error> {
	SLOT_LIST
		.iter()
		.filter_map(|&slot| {
			field
				.get(&format!("picture_{slot}"))
				.filter(|html| !html.trim().is_empty())
				.map(|html| note_picture(slot, html))
		})
		.collect()
}

fn note_picture(slot: u8, html: &str) -> Result<NotePicture, Error> {
	let what = format!("picture_{slot}");
	let source = image_source(html).ok_or_else(|| Error::parse(&what, &"no <img src=\"...\">"))?;
	let extension = Path::new(source)
		.extension()
		.and_then(OsStr::to_str)
		.ok_or_else(|| Error::parse(&what, &format!("{source} has no extension")))?;
	Ok(NotePicture {
		file: format!(
			"{}{}",
			picture_file_prefix(slot),
			standard_extension(extension)
		),
		slot,
		source: source.to_owned(),
	})
}

fn image_source(html: &str) -> Option<&str> {
	let (_, after) = html.split_once(SOURCE_ATTRIBUTE)?;
	let mut letter_list = after.chars();
	let quote = letter_list
		.next()
		.filter(|letter| QUOTE_LIST.contains(letter))?;
	let (source, _) = letter_list.as_str().split_once(quote)?;
	Some(source).filter(|found| !found.is_empty())
}

fn standard_extension(extension: &str) -> String {
	let lowercase = extension.to_lowercase();
	if lowercase == JPEG_EXTENSION {
		JPG_EXTENSION.to_owned()
	} else {
		lowercase
	}
}
