use std::ffi::OsStr;
use std::path::Path;

use crate::picture::Picture;

#[must_use]
pub fn picture_media_name(model: &str, id: &str, picture: &Picture) -> String {
	let extension = Path::new(&picture.file)
		.extension()
		.and_then(OsStr::to_str)
		.unwrap_or_default();
	media_name(model, id, picture.slot, extension)
}

#[must_use]
pub fn media_name(model: &str, id: &str, slot: u8, extension: &str) -> String {
	format!("{model}-{id}-{slot}.{extension}")
}

#[must_use]
pub fn picture_field_pair(
	model: &str,
	id: &str,
	slot: u8,
	picture: Option<&Picture>,
) -> [(String, String); 2] {
	[
		(
			format!("picture_{slot}"),
			picture.map_or_default(|found| {
				format!("<img src=\"{}\">", picture_media_name(model, id, found))
			}),
		),
		(
			format!("picture_kind_{slot}"),
			picture.map_or_default(|found| found.kind.to_string()),
		),
	]
}
