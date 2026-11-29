extern crate alloc;

use alloc::collections::BTreeMap;

use html_text::html_from_text;
use item::{Entry, Item, TextField};

use crate::model::MODEL_NAME;

pub(crate) const FIELD_LIST: [&str; 18] = [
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
	"image",
	"caption",
	"rank",
];

#[must_use]
pub(crate) fn fields(
	item: &Item,
	entry: &Entry,
	rank_label: &str,
	media_name: &str,
) -> BTreeMap<String, String> {
	let mut map = BTreeMap::from([
		("id".to_owned(), item.id.clone()),
		("image".to_owned(), format!("<img src=\"{media_name}\">")),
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
	for field in TextField::ALL {
		map.extend([(
			field.note_name().to_owned(),
			html_from_text(item.text(field).unwrap_or_default()),
		)]);
	}
	map
}

#[must_use]
pub(crate) fn media_name(id: &str, extension: &str) -> String {
	format!("{MODEL_NAME}-{id}.{extension}")
}
