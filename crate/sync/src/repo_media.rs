use anki::Collection;
use store::Store;
use subject::Media;

use crate::error::Error;
use crate::push::push_media;

const MEDIA_DIR: &str = "anki/media";

pub(crate) fn push_repo_media(
	collection: &dyn Collection,
	repo_store: &Store,
) -> Result<(), Error> {
	let media_list: Vec<Media> = repo_store
		.file_tree(MEDIA_DIR)?
		.into_iter()
		.filter_map(media_of)
		.collect();
	push_media(collection, repo_store, &media_list)
}

fn media_of(path: String) -> Option<Media> {
	path.strip_prefix(MEDIA_DIR)
		.and_then(|rest| rest.strip_prefix('/'))
		.filter(|name| !name.contains('/'))
		.map(str::to_owned)
		.map(|anki_name| Media { anki_name, path })
}
