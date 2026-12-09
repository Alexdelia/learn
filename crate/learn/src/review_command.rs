use std::io::Write;

use geography::{Geography, Item, warning_list};
use geography_source::{REVIEW_FILE, review_page};
use store::Store;
use subject::Subject as _;

use crate::error::Error;
use crate::world::World;

pub(crate) fn review_command(
	id_list: &[String],
	world: &World<'_>,
	out: &mut dyn Write,
) -> Result<(), Error> {
	let item_store = Store::new(world.root.join(Geography.name().dir));
	let page = review_page(&item_store, id_list, &item_warning_list)?;
	Store::new(world.root.clone()).write(REVIEW_FILE, page.as_bytes())?;
	writeln!(out, "wrote {REVIEW_FILE}")?;
	Ok(())
}

fn item_warning_list(item: &Item) -> Vec<String> {
	warning_list(item).iter().map(ToString::to_string).collect()
}
