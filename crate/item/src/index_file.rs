use store::{Error, Store};

pub const INDEX_FILE: &str = "index.tsv";

pub fn index_text(store: &Store) -> Result<String, Error> {
	store.read_required_text(INDEX_FILE)
}
