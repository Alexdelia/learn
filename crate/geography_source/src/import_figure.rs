use crate::error::Error;
use crate::import_dated::{DatedFigure, write_figure};
use crate::import_entry::Entry;
use crate::import_source::RowSource;
use crate::number_value::{decimal_value, integer_value};
use crate::wikidata_entity::wikidata_entity_url;

const AREA_INDICATOR: &str = "AG.SRF.TOTL.K2";
const POPULATION_INDICATOR: &str = "SP.POP.TOTL";

pub(crate) fn import_population(
	entry: &mut Entry<'_>,
	source: &RowSource<'_>,
) -> Result<(), Error> {
	let row = source.row;
	let figure = source
		.world_bank_row
		.and_then(|bank| bank.population.zip(bank.population_year))
		.filter(|&(count, _year)| count > 0)
		.map(|(count, year)| DatedFigure {
			source: world_bank_url(&row.alpha_3, POPULATION_INDICATOR, year),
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
		.and_then(|bank| bank.area_tenth.zip(bank.area_year))
		.map(|(tenth, year)| DatedFigure {
			source: world_bank_url(&row.alpha_3, AREA_INDICATOR, year),
			value: decimal_value(tenth),
			year,
		})
		.or_else(|| {
			row.area_tenth.map(|tenth| DatedFigure {
				source: wikidata_entity_url(&row.qid),
				value: decimal_value(tenth),
				year: source.fetched_year,
			})
		});
	write_figure(entry, "area", figure)
}

fn world_bank_url(alpha_3: &str, indicator: &str, year: u16) -> String {
	format!(
		"https://api.worldbank.org/v2/country/{alpha_3}/indicator/{indicator}?format=json&date={year}"
	)
}
