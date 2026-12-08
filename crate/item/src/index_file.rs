use store::{Error, Store};

pub const INDEX_FILE: &str = "index.tsv";

pub fn index_text(store: &Store) -> Result<String, Error> {
	store.read_required_text(INDEX_FILE)
}

pub fn write_index_text(store: &Store, text: &str) -> Result<(), Error> {
	store.write(INDEX_FILE, text.as_bytes())
}
