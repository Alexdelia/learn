use store::Store;
use subject::{ItemView, Subject};

use crate::error::Error;
use crate::repo_progress::{RepoProgress, load_progress};

#[derive(Clone, Debug)]
pub(crate) struct Loaded {
	pub progress: RepoProgress,
	pub view: ItemView,
}

pub(crate) fn load_all(subject: &dyn Subject, store: &Store) -> Result<Vec<Loaded>, Error> {
	subject
		.load(store)?
		.into_iter()
		.map(|view| {
			load_progress(store, &view.id, subject.card_list())
				.map(|progress| Loaded { progress, view })
		})
		.collect()
}
