use std::ffi::OsStr;
use std::path::Path;

use item::Picture;

const MODEL: &str = "learn-geography";

#[must_use]
pub fn picture_media_name(id: &str, picture: &Picture) -> String {
	let extension = Path::new(&picture.file)
		.extension()
		.and_then(OsStr::to_str)
		.unwrap_or_default();
	media_name(id, picture.slot, extension)
}

#[must_use]
pub fn media_name(id: &str, slot: u8, extension: &str) -> String {
	format!("{MODEL}-{id}-{slot}.{extension}")
}
