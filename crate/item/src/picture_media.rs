use crate::file_extension::file_extension;
use crate::image_html::image_html;
use crate::picture::Picture;

#[must_use]
pub fn picture_media_name(model: &str, id: &str, picture: &Picture) -> String {
	media_name(model, id, picture.slot, file_extension(&picture.file))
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
			picture.map_or_default(|found| image_html(&picture_media_name(model, id, found))),
		),
		(
			format!("picture_kind_{slot}"),
			picture.map_or_default(|found| found.kind.to_string()),
		),
	]
}
