use item::file_extension;
use subject::Media;

use crate::outline::Outline;

pub(crate) fn outline_media_name(model: &str, id: &str, outline: &Outline) -> String {
	format!("{model}-{id}-outline.{}", file_extension(&outline.file))
}

pub(crate) fn outline_media_list(model: &str, id: &str, outline: Option<&Outline>) -> Vec<Media> {
	outline
		.map(|found| Media {
			anki_name: outline_media_name(model, id, found),
			path: format!("{id}/{}", found.file),
		})
		.into_iter()
		.collect()
}
