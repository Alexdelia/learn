use anki::{Collection, Model};
use store::Store;
use subject::Subject;

use crate::error::Error;
use crate::load::{Loaded, load_all};
use crate::state::{State, load_state};
use crate::step::Context;

pub(crate) struct Scope<'scope> {
	pub context: Context<'scope>,
	pub loaded_list: Vec<Loaded>,
	pub model: Model,
	pub previous: State,
}

pub(crate) fn load_scope<'scope>(
	collection: &'scope dyn Collection,
	subject: &'scope dyn Subject,
	store: &'scope Store,
) -> Result<Scope<'scope>, Error> {
	let loaded_list = load_all(subject, store)?;
	let previous = load_state(store)?;
	let model = subject.model(store)?;
	Ok(Scope {
		context: Context {
			collection,
			name: subject.name(),
			store,
			subject,
		},
		loaded_list,
		model,
		previous,
	})
}
