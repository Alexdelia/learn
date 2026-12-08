use store::Store;

use crate::error::Error;
use crate::index::{Entry, parse_index};

pub fn read_index(store: &Store) -> Result<Vec<Entry>, Error> {
	parse_index(&store.index_text()?)
}
