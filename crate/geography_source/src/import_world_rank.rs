use geography::{Kind, parse_item};
use item::set_value;
use toml_edit::Table;

use crate::entry_map::EntryMap;
use crate::error::Error;
use crate::import_entry::Entry;
use crate::number_value::integer_value;

struct Figure {
	area: Option<u64>,
	population: Option<u64>,
}

pub(crate) fn import_world_rank(entry_map: &mut EntryMap<'_>) -> Result<(), Error> {
	let figure_list = entry_map
		.values()
		.map(figure)
		.collect::<Result<Vec<Figure>, Error>>()?;
	let area_list: Vec<u64> = figure_list.iter().filter_map(|found| found.area).collect();
	let population_list: Vec<u64> = figure_list
		.iter()
		.filter_map(|found| found.population)
		.collect();
	for (entry, found) in entry_map.values_mut().zip(figure_list) {
		write_world_rank(
			entry,
			rank(found.population, &population_list),
			rank(found.area, &area_list),
		);
	}
	Ok(())
}

fn figure(entry: &Entry<'_>) -> Result<Figure, Error> {
	let item = parse_item(&entry.document.to_string())
		.map_err(|error| entry.problem(&error.to_string()))?;
	let is_ranked = matches!(item.kind, Kind::Country | Kind::Territory);
	Ok(Figure {
		area: item.area.filter(|_| is_ranked).map(|dated| dated.value.0),
		population: item
			.population
			.filter(|_| is_ranked)
			.map(|dated| dated.value),
	})
}

fn rank(figure: Option<u64>, all_list: &[u64]) -> Option<u16> {
	let found = figure?;
	let larger = all_list.iter().filter(|&&other| other > found).count();
	Some(u16::try_from(larger.saturating_add(1)).unwrap_or(u16::MAX))
}

fn write_world_rank(entry: &mut Entry<'_>, population: Option<u16>, area: Option<u16>) {
	if population.is_none() && area.is_none() {
		let _removed = entry.document.remove("world_rank");
		return;
	}
	let mut world_rank = Table::new();
	for (key, found) in [("population", population), ("area", area)] {
		if let Some(number) = found {
			set_value(&mut world_rank, key, integer_value(u64::from(number)));
		}
	}
	entry.replace_table("world_rank", world_rank);
}
