use clock::Clock;
use transport::Transport;

use crate::alpha_3_alias::world_bank_alpha_3;
use crate::error::Error;
use crate::snapshot::Snapshot;
use crate::wikidata_row::WikidataRow;
use crate::world_bank_page::{Latest, latest_by_alpha_3};
use crate::world_bank_row::WorldBankRow;

pub const WORLD_BANK: &str = "world_bank";
pub const WORLD_BANK_AREA: &str =
	"https://api.worldbank.org/v2/country/all/indicator/AG.SRF.TOTL.K2";
pub const WORLD_BANK_POPULATION: &str =
	"https://api.worldbank.org/v2/country/all/indicator/SP.POP.TOTL";
const ALL_COUNTRY: &str = "/country/all/";
const API_ROOT: &str = "https://api.worldbank.org/";
const KILOMETRE_TO_TENTH: i8 = 1;
const PERSON: i8 = 0;

pub fn world_bank_snapshot(
	transport: &dyn Transport,
	clock: &dyn Clock,
	wikidata_row_list: &[WikidataRow],
) -> Result<Snapshot<WorldBankRow>, Error> {
	let year = clock.now().year();
	let population = latest_by_alpha_3(transport, WORLD_BANK_POPULATION, PERSON, year)?;
	let area = latest_by_alpha_3(transport, WORLD_BANK_AREA, KILOMETRE_TO_TENTH, year)?;
	let row_list = wikidata_row_list
		.iter()
		.filter_map(|row| world_bank_row(world_bank_alpha_3(&row.alpha_3), &population, &area))
		.collect();
	let source = format!("{WORLD_BANK_POPULATION}, {WORLD_BANK_AREA}");
	Ok(Snapshot::new(&source, clock, row_list))
}

fn world_bank_row(
	alpha_3: &str,
	population_by_alpha_3: &Latest,
	area_by_alpha_3: &Latest,
) -> Option<WorldBankRow> {
	let (population_year, population) = population_by_alpha_3.get(alpha_3).copied().unzip();
	let (area_year, area_tenth) = area_by_alpha_3.get(alpha_3).copied().unzip();
	(population.is_some() || area_tenth.is_some()).then(|| WorldBankRow {
		alpha_3: alpha_3.to_owned(),
		area_tenth,
		area_year,
		population,
		population_year,
	})
}

pub(crate) fn country_indicator_url(series: &str, alpha_3: &str, year: u16) -> String {
	format!(
		"{}?format=json&date={year}",
		series.replacen(ALL_COUNTRY, &format!("/country/{alpha_3}/"), 1)
	)
}

pub(crate) fn is_world_bank_url(url: &str) -> bool {
	url.starts_with(API_ROOT)
}
