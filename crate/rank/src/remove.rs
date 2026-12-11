use store::Store;

use crate::error::Error;
use crate::load::{RANK_FILE, load};
use crate::rank_file::{RankFile, render};

pub fn remove(store: &Store, id: &str) -> Result<(), Error> {
	let Some(file) = load(store)? else {
		return Ok(());
	};
	let ranked: Vec<_> = file
		.ranked
		.iter()
		.filter(|ranked| ranked.id != id)
		.cloned()
		.collect();
	if ranked.len() == file.ranked.len() {
		return Ok(());
	}
	if ranked.is_empty() {
		return store.remove(RANK_FILE).map_err(Error::Store);
	}
	write(store, &RankFile { ranked, ..file })
}

fn write(store: &Store, file: &RankFile) -> Result<(), Error> {
	render(file).and_then(|text| {
		store
			.write(RANK_FILE, text.as_bytes())
			.map_err(Error::Store)
	})?;
	Ok(())
}
