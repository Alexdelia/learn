use std::ffi::OsStr;
use std::path::Path;

use item::Picture;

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
