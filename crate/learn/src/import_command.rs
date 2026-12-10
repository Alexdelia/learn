use std::io::Write;

use geography::Geography;
use geography_source::{ImportReport, NATURAL_EARTH_FILE, import};
use store::Store;
use subject::Subject as _;

use crate::error::Error;
use crate::world::World;

pub(crate) fn import_command(world: &World<'_>, out: &mut dyn Write) -> Result<(), Error> {
	let text = Store::new(world.root.clone())
		.read_text(NATURAL_EARTH_FILE)?
		.ok_or_else(|| {
			Error::Command(format!(
				"{NATURAL_EARTH_FILE} is missing, run `learn source natural-earth`"
			))
		})?;
	let feature_list =
		outline::parse_feature_list(&text).map_err(|error| Error::Command(error.to_string()))?;
	let item_store = Store::new(world.root.join(Geography.name().dir));
	let report = import(&item_store, &feature_list, world.transport)?;
	write!(out, "{}", render_report(&report))?;
	Ok(())
}

fn render_report(report: &ImportReport) -> String {
	let section_list = [
		("created", report.created.clone()),
		("refreshed", report.refreshed.clone()),
		("outline missing", report.outline_missing.clone()),
		("flag missing", report.flag_missing.clone()),
		(
			"flag failed",
			report
				.flag_failed
				.iter()
				.map(|failed| format!("{} ({})", failed.0, failed.1))
				.collect(),
		),
		(
			"ambiguous",
			report
				.ambiguous
				.iter()
				.map(|pair| format!("{}.{}", pair.0, pair.1))
				.collect(),
		),
	];
	let count_list: Vec<String> = section_list
		.iter()
		.map(|section| format!("{} {}\n", section.0, section.1.len()))
		.collect();
	let line_list: Vec<String> = section_list
		.iter()
		.filter(|section| !section.1.is_empty())
		.map(|section| format!("{}: {}\n", section.0, section.1.join(", ")))
		.collect();
	format!("{}{}", count_list.concat(), line_list.concat())
}
