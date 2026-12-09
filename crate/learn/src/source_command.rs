use std::io::Write;

use clap::Subcommand;
use geography::Geography;
use geography_source::{
	NATURAL_EARTH_FILE, PEW, WIKIDATA, WORLD_BANK, WikidataRow, download_natural_earth,
	pew_snapshot, read_snapshot, snapshot_path, wikidata_snapshot, world_bank_snapshot,
	write_snapshot,
};
use store::Store;
use subject::Subject as _;

use crate::error::Error;
use crate::world::World;

#[derive(Subcommand)]
pub(crate) enum SourceCommand {
	#[command(about = "Download Natural Earth admin-0 map units into .cache/natural-earth/")]
	NaturalEarth,
	#[command(about = "Read Pew's religious composition CSV into geography/source/pew.json")]
	Pew { csv: String },
	#[command(about = "Fetch ISO 3166-1 entries from Wikidata into geography/source/wikidata.json")]
	Wikidata,
	#[command(about = "Fetch World Bank population and area into geography/source/world_bank.json")]
	WorldBank,
}

pub(crate) fn source_command(
	source: SourceCommand,
	world: &World<'_>,
	out: &mut dyn Write,
) -> Result<(), Error> {
	let store = Store::new(world.root.join(Geography.name().dir));
	let report = match source {
		SourceCommand::NaturalEarth => natural_earth_report(world),
		SourceCommand::Pew { csv } => pew_report(&csv, &store, world),
		SourceCommand::Wikidata => wikidata_report(&store, world),
		SourceCommand::WorldBank => world_bank_report(&store, world),
	}?;
	write!(out, "{report}")?;
	Ok(())
}

fn written(name: &str, row_count: usize) -> String {
	format!(
		"wrote {row_count} rows to {}/{}\n",
		Geography.name().dir,
		snapshot_path(name)
	)
}

fn natural_earth_report(world: &World<'_>) -> Result<String, Error> {
	let size = download_natural_earth(world.source_transport, &Store::new(world.root.clone()))?;
	Ok(format!("wrote {size} bytes to {NATURAL_EARTH_FILE}\n"))
}

fn pew_report(csv: &str, store: &Store, world: &World<'_>) -> Result<String, Error> {
	let text = Store::new(world.root.clone()).read_required_text(csv)?;
	let wikidata = read_snapshot::<WikidataRow>(store, WIKIDATA)?;
	let table = pew_snapshot(&text, world.clock, &wikidata.row_list)?;
	write_snapshot(store, PEW, &table.snapshot)?;
	let unmatched = if table.unmatched_list.is_empty() {
		String::new()
	} else {
		format!(
			"not matched to an entry: {}\n",
			table.unmatched_list.join(", ")
		)
	};
	Ok(format!(
		"{}{unmatched}",
		written(PEW, table.snapshot.row_list.len())
	))
}

fn wikidata_report(store: &Store, world: &World<'_>) -> Result<String, Error> {
	let snapshot = wikidata_snapshot(world.source_transport, world.clock)?;
	write_snapshot(store, WIKIDATA, &snapshot)?;
	Ok(written(WIKIDATA, snapshot.row_list.len()))
}

fn world_bank_report(store: &Store, world: &World<'_>) -> Result<String, Error> {
	let wikidata = read_snapshot::<WikidataRow>(store, WIKIDATA)?;
	let snapshot = world_bank_snapshot(world.source_transport, world.clock, &wikidata.row_list)?;
	write_snapshot(store, WORLD_BANK, &snapshot)?;
	Ok(written(WORLD_BANK, snapshot.row_list.len()))
}
