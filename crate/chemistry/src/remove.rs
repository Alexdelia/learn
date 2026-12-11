use item::{INDEX_FILE, remove_index_entry};
use store::Store;
use subject::Error;

pub(crate) fn remove(store: &Store, id: &str) -> Result<(), Error> {
	store.check_item(id)?;
	remove_index_row(store, id)?;
	rank::remove(store, id)?;
	Ok(store.remove_item(id)?)
}

fn remove_index_row(store: &Store, id: &str) -> Result<(), Error> {
	let Some(text) = store.read_text(INDEX_FILE)? else {
		return Ok(());
	};
	let removed = remove_index_entry(&text, id)?;
	if removed != text {
		store.write(INDEX_FILE, removed.as_bytes())?;
	}
	Ok(())
}
