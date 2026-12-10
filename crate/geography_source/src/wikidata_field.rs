use geography::Driving;

use crate::commons_file::commons_file;
use crate::wikidata_area::area_pick;
use crate::wikidata_group::{Group, entity_id};
use crate::wikidata_population::population_pick;
use crate::wikidata_row::{Currency, WikidataRow};

pub(crate) const AREA_YEAR_FIELD: &str = "area_year";
const CURRENCY_FIELD: &str = "currency";
const LEFT_TRAFFIC: &str = "Q11920728";
const POPULATION_FIELD: &str = "population";
const RIGHT_TRAFFIC: &str = "Q14565199";
const SINGLE_FIELD_LIST: [(&str, &str); 11] = [
	("alpha2", "alpha_2"),
	("alpha3", "alpha_3"),
	("area", "area_tenth"),
	("driving", "driving"),
	("flag", "flag"),
	("ioc", "ioc"),
	("label", "label"),
	("map", "map"),
	("phone", "phone"),
	("vehicle", "vehicle"),
	("wikipedia", "wikipedia"),
];

#[derive(Debug)]
pub(crate) struct MissingAlpha3 {
	pub alpha_2: String,
}

pub(crate) fn wikidata_row(qid: &str, group: &Group<'_>) -> Result<WikidataRow, MissingAlpha3> {
	let alpha_2 = group.first("alpha2").unwrap_or_default();
	let Some(alpha_3) = group.first("alpha3") else {
		return Err(MissingAlpha3 { alpha_2 });
	};
	let population = population_pick(group);
	let (population_count, population_year) = population.latest.unzip();
	let area = area_pick(group);
	let mut ambiguous = ambiguous_list(group);
	ambiguous.extend(population.tied.then(|| POPULATION_FIELD.to_owned()));
	ambiguous
		.extend((area.tenth.is_some() && area.year.is_none()).then(|| AREA_YEAR_FIELD.to_owned()));
	ambiguous.sort_unstable();
	Ok(WikidataRow {
		alpha_2,
		alpha_3,
		ambiguous,
		area_tenth: area.tenth,
		area_year: area.year,
		currency: currency_list(group),
		driving: group.first("driving").and_then(|uri| driving(&uri)),
		flag: group.first("flag").map(|url| commons_file(&url)),
		ioc: group.first("ioc"),
		label: group.first("label"),
		map: group.first("map").map(|url| commons_file(&url)),
		phone: group.first("phone"),
		population: population_count,
		population_year,
		qid: qid.to_owned(),
		tld: group.all("tld"),
		vehicle: group.first("vehicle"),
		wikipedia: group.first("wikipedia"),
	})
}

fn ambiguous_list(group: &Group<'_>) -> Vec<String> {
	let mut ambiguous: Vec<String> = SINGLE_FIELD_LIST
		.iter()
		.filter(|&&(key, _field)| group.all(key).len() > 1)
		.map(|&(_key, field)| field.to_owned())
		.collect();
	let unclear_currency = group.split("currency").values().any(is_unclear_currency);
	ambiguous.extend(unclear_currency.then(|| CURRENCY_FIELD.to_owned()));
	ambiguous
}

fn is_unclear_currency(currency: &Group<'_>) -> bool {
	currency.first("currencyName").is_none()
		|| currency.all("currencyCode").len() > 1
		|| currency.all("currencySymbol").len() > 1
}

fn currency_list(group: &Group<'_>) -> Vec<Currency> {
	group
		.split("currency")
		.into_iter()
		.map(|(id, currency)| {
			let code = currency.first("currencyCode");
			Currency {
				name: currency
					.first("currencyName")
					.or_else(|| code.clone())
					.unwrap_or(id),
				code,
				symbol: currency.first("currencySymbol"),
			}
		})
		.collect()
}

fn driving(uri: &str) -> Option<Driving> {
	match entity_id(uri).as_str() {
		LEFT_TRAFFIC => Some(Driving::Left),
		RIGHT_TRAFFIC => Some(Driving::Right),
		_ => None,
	}
}
