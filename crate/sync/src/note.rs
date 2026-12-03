extern crate alloc;

use alloc::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::Path;

use html_text::html_from_text;
use item::{Entry, Item, Picture, SLOT_LIST, TextField};

use crate::model::MODEL_NAME;

pub(crate) const FIELD_LIST: [&str; 34] = [
	"id",
	"kind",
	"name",
	"symbol",
	"number",
	"composition",
	"hook",
	"name_origin",
	"discovery_who",
	"discovery_when",
	"discovery_where",
	"found_in",
	"uses",
	"radioactive",
	"known_for",
	"rank",
	"picture_1",
	"picture_kind_1",
	"caption_1",
	"picture_2",
	"picture_kind_2",
	"caption_2",
	"picture_3",
	"picture_kind_3",
	"caption_3",
	"picture_4",
	"picture_kind_4",
	"caption_4",
	"picture_5",
	"picture_kind_5",
	"caption_5",
	"picture_6",
	"picture_kind_6",
	"caption_6",
];

#[must_use]
pub(crate) fn fields(item: &Item, entry: &Entry, rank_label: &str) -> BTreeMap<String, String> {
	let mut map = BTreeMap::from([
		("id".to_owned(), item.id.clone()),
		("kind".to_owned(), item.kind.to_string()),
		(
			"number".to_owned(),
			item.number
				.or(entry.number)
				.map_or_default(|number| number.to_string()),
		),
		(
			"radioactive".to_owned(),
			if item.radioactive == Some(true) {
				"radioactive".to_owned()
			} else {
				String::new()
			},
		),
		("rank".to_owned(), rank_label.to_owned()),
		(
			"symbol".to_owned(),
			item.symbol
				.clone()
				.or_else(|| entry.symbol.clone())
				.unwrap_or_default(),
		),
	]);
	for field in TextField::ALL
		.into_iter()
		.filter(|field| FIELD_LIST.contains(&field.note_name().as_str()))
	{
		map.extend([(
			field.note_name(),
			html_from_text(item.text(field).unwrap_or_default()),
		)]);
	}
	for slot in SLOT_LIST {
		map.extend(picture_fields(item, slot));
	}
	map
}

fn picture_fields(item: &Item, slot: u8) -> [(String, String); 2] {
	let picture = item.picture(slot);
	[
		(
			format!("picture_{slot}"),
			picture.map_or_default(|found| {
				format!("<img src=\"{}\">", picture_media_name(&item.id, found))
			}),
		),
		(
			format!("picture_kind_{slot}"),
			picture.map_or_default(|found| found.kind.to_string()),
		),
	]
}

#[must_use]
pub(crate) fn picture_media_name(id: &str, picture: &Picture) -> String {
	let extension = Path::new(&picture.file)
		.extension()
		.and_then(OsStr::to_str)
		.unwrap_or_default();
	media_name(id, picture.slot, extension)
}

#[must_use]
pub(crate) fn media_name(id: &str, slot: u8, extension: &str) -> String {
	format!("{MODEL_NAME}-{id}-{slot}.{extension}")
}
