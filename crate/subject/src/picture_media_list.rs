use item::{Picture, picture_media_name};

use crate::media::Media;

#[must_use]
pub fn picture_media_list(model: &str, id: &str, picture_list: &[Picture]) -> Vec<Media> {
	picture_list
		.iter()
		.map(|picture| Media {
			anki_name: picture_media_name(model, id, picture),
			path: format!("{id}/{}", picture.file),
		})
		.collect()
}
