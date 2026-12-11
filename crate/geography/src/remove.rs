use store::Store;
use subject::Error;

use crate::order_file::{ORDER_FILE, parse, render};

pub(crate) fn remove(store: &Store, id: &str) -> Result<(), Error> {
	store.check_item(id)?;
	remove_order_row(store, id)?;
	rank::remove(store, id)?;
	Ok(store.remove_item(id)?)
}

fn remove_order_row(store: &Store, id: &str) -> Result<(), Error> {
	let Some(text) = store.read_text(ORDER_FILE)? else {
		return Ok(());
	};
	let saved = parse(&text)?;
	let mut kept = saved.clone();
	kept.position_map.retain(|key, _position| key.id != id);
	if kept == saved {
		return Ok(());
	}
	render(&kept).and_then(|rendered| {
		store
			.write(ORDER_FILE, rendered.as_bytes())
			.map_err(Error::from)
	})?;
	Ok(())
}
