use store::Store;

use crate::error::Error;
use crate::index::{Entry, parse_index};
use crate::index_file::index_text;

pub fn read_index(store: &Store) -> Result<Vec<Entry>, Error> {
	parse_index(&index_text(store)?)
}
