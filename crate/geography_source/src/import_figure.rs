use crate::error::Error;
use crate::import_dated::{DatedFigure, write_figure};
use crate::import_entry::Entry;
use crate::import_source::RowSource;
use crate::number_value::{decimal_value, integer_value};
use crate::wikidata_entity::wikidata_entity_url;
use crate::world_bank::{WORLD_BANK_AREA, WORLD_BANK_POPULATION, country_indicator_url};

pub(crate) fn import_population(
	entry: &mut Entry<'_>,
	source: &RowSource<'_>,
) -> Result<(), Error> {
	let row = source.row;
	let figure = source
		.world_bank_row
		.and_then(|bank| {
			bank.population
				.zip(bank.population_year)
				.map(|(count, year)| (bank, count, year))
		})
		.filter(|&(_bank, count, _year)| count > 0)
		.map(|(bank, count, year)| DatedFigure {
			source: country_indicator_url(WORLD_BANK_POPULATION, &bank.alpha_3, year),
			value: integer_value(count),
			year,
		})
		.or_else(|| {
			row.population
				.zip(row.population_year)
				.filter(|&(count, _year)| count > 0)
				.map(|(count, year)| DatedFigure {
					source: wikidata_entity_url(&row.qid),
					value: integer_value(count),
					year,
				})
		});
	write_figure(entry, "population", figure)
}

pub(crate) fn import_area(entry: &mut Entry<'_>, source: &RowSource<'_>) -> Result<(), Error> {
	let row = source.row;
	let figure = source
		.world_bank_row
		.and_then(|bank| {
			bank.area_tenth
				.zip(bank.area_year)
				.map(|(tenth, year)| (bank, tenth, year))
		})
		.map(|(bank, tenth, year)| DatedFigure {
			source: country_indicator_url(WORLD_BANK_AREA, &bank.alpha_3, year),
			value: decimal_value(tenth),
			year,
		})
		.or_else(|| {
			row.area_tenth
				.zip(row.area_year)
				.map(|(tenth, year)| DatedFigure {
					source: wikidata_entity_url(&row.qid),
					value: decimal_value(tenth),
					year,
				})
		});
	write_figure(entry, "area", figure)
}
