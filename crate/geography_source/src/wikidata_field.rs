use crate::commons_file::commons_file;
use crate::decimal::scaled;
use crate::wikidata_group::{Group, entity_id};
use crate::wikidata_population::population_pick;
use crate::wikidata_row::{Currency, Driving, WikidataRow};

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
const SQUARE_METRE_TO_TENTH_KILOMETRE: i8 = -5;

pub(crate) fn wikidata_row(qid: &str, group: &Group<'_>) -> Option<WikidataRow> {
	let population = population_pick(group);
	let (population_count, population_year) = population.latest.unzip();
	let mut ambiguous = ambiguous_list(group);
	ambiguous.extend(population.tied.then(|| POPULATION_FIELD.to_owned()));
	ambiguous.sort_unstable();
	Some(WikidataRow {
		alpha_2: group.first("alpha2").unwrap_or_default(),
		alpha_3: group.first("alpha3")?,
		ambiguous,
		area_tenth: group
			.all("area")
			.iter()
			.filter_map(|text| scaled(text, SQUARE_METRE_TO_TENTH_KILOMETRE))
			.max(),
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
	let unnamed_currency = group
		.split("currency")
		.values()
		.any(|currency| currency.first("currencyName").is_none());
	ambiguous.extend(unnamed_currency.then(|| CURRENCY_FIELD.to_owned()));
	ambiguous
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
