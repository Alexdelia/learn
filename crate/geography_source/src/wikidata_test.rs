use geography::Driving;
use jiff::civil::date;
use jiff::tz::TimeZone;
use serde_json::{Map, Value, json};
use test_support::{FakeClock, FakeTransport};

use crate::error::Error;
use crate::wikidata::{parse_wikidata, wikidata_snapshot, wikidata_url};
use crate::wikidata_row::{Currency, WikidataRow};

const ENTITY: &str = "http://www.wikidata.org/entity/";
const FILE_PATH: &str = "http://commons.wikimedia.org/wiki/Special:FilePath/";

fn binding(pair_list: &[(&str, &str)]) -> Value {
	let map: Map<String, Value> = pair_list
		.iter()
		.map(|&(key, value)| (key.to_owned(), json!({"type": "literal", "value": value})))
		.collect();
	Value::Object(map)
}

fn body(binding_list: &[Value]) -> Vec<u8> {
	json!({"head": {"vars": []}, "results": {"bindings": binding_list}})
		.to_string()
		.into_bytes()
}

fn parsed(binding_list: &[Value]) -> Vec<WikidataRow> {
	parse_wikidata(&body(binding_list)).unwrap().row_list
}

fn entity(id: &str) -> String {
	format!("{ENTITY}{id}")
}

fn bare(id: &str, alpha_2: &str, alpha_3: &str) -> Vec<(String, String)> {
	vec![
		("item".to_owned(), entity(id)),
		("alpha2".to_owned(), alpha_2.to_owned()),
		("alpha3".to_owned(), alpha_3.to_owned()),
	]
}

fn with(base: &[(String, String)], extra_list: &[(&str, &str)]) -> Value {
	let mut pair_list: Vec<(&str, &str)> = base
		.iter()
		.map(|pair| (pair.0.as_str(), pair.1.as_str()))
		.collect();
	pair_list.extend_from_slice(extra_list);
	binding(&pair_list)
}

fn france() -> Value {
	let euro = entity("Q4916");
	let right = entity("Q14565199");
	let flag = format!("{FILE_PATH}Flag%20of%20France.svg");
	let map = format!("{FILE_PATH}EU-France%20%28orthographic%20projection%29.svg");
	with(
		&bare("Q142", "FR", "FRA"),
		&[
			("label", "France"),
			("wikipedia", "France"),
			("tld", ".fr"),
			("ioc", "FRA"),
			("phone", "+33"),
			("vehicle", "F"),
			("currency", &euro),
			("currencyName", "euro"),
			("currencyCode", "EUR"),
			("currencySymbol", "\u{20ac}"),
			("driving", &right),
			("area", "643801000000"),
			("areaTime", "2020-01-01T00:00:00Z"),
			("population", "68373433"),
			("populationTime", "2024-01-01T00:00:00Z"),
			("flag", &flag),
			("map", &map),
		],
	)
}

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 12, 9)
			.at(0, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

#[test]
fn full_row_parsed() {
	assert_eq!(
		parsed(&[france()]),
		vec![WikidataRow {
			qid: "Q142".to_owned(),
			alpha_2: "FR".to_owned(),
			alpha_3: "FRA".to_owned(),
			ambiguous: Vec::new(),
			label: Some("France".to_owned()),
			wikipedia: Some("France".to_owned()),
			tld: vec![".fr".to_owned()],
			ioc: Some("FRA".to_owned()),
			phone: Some("+33".to_owned()),
			vehicle: Some("F".to_owned()),
			currency: vec![Currency {
				name: "euro".to_owned(),
				code: Some("EUR".to_owned()),
				symbol: Some("\u{20ac}".to_owned()),
			}],
			driving: Some(Driving::Right),
			area_tenth: Some(6_438_010),
			area_year: Some(2020),
			population: Some(68_373_433),
			population_year: Some(2024),
			flag: Some("Flag of France.svg".to_owned()),
			map: Some("EU-France (orthographic projection).svg".to_owned()),
		}]
	);
}

#[test]
fn several_currency_kept() {
	let base = bare("Q954", "ZW", "ZWE");
	let dollar = entity("Q4917");
	let rand = entity("Q181907");

	let row_list = parsed(&[
		with(
			&base,
			&[
				("currency", &dollar),
				("currencyName", "United States dollar"),
				("currencyCode", "USD"),
			],
		),
		with(
			&base,
			&[("currency", &rand), ("currencyName", "South African rand")],
		),
	]);

	assert_eq!(
		row_list[0].currency,
		vec![
			Currency {
				name: "South African rand".to_owned(),
				code: None,
				symbol: None,
			},
			Currency {
				name: "United States dollar".to_owned(),
				code: Some("USD".to_owned()),
				symbol: None,
			},
		]
	);
}

#[test]
fn currency_without_english_label_named_by_code() {
	let base = bare("Q954", "ZW", "ZWE");
	let gold = entity("Q125352135");

	let row_list = parsed(&[with(&base, &[("currency", &gold), ("currencyCode", "ZWG")])]);

	assert_eq!(row_list[0].currency[0].name, "ZWG");
	assert_eq!(row_list[0].ambiguous, vec!["currency".to_owned()]);
}

#[test]
fn currency_without_label_or_code_named_by_its_item() {
	let base = bare("Q954", "ZW", "ZWE");
	let gold = entity("Q125352135");

	let row_list = parsed(&[with(&base, &[("currency", &gold)])]);

	assert_eq!(row_list[0].currency[0].name, "Q125352135");
}

#[test]
fn missing_value_absent() {
	let row_list = parsed(&[with(&bare("Q1", "AQ", "ATA"), &[])]);

	let row = &row_list[0];
	assert_eq!(row.label, None);
	assert_eq!(row.ioc, None);
	assert_eq!(row.population, None);
	assert_eq!(row.tld, Vec::<String>::new());
	assert_eq!(row.currency, Vec::<Currency>::new());
	assert_eq!(
		serde_json::to_value(row).unwrap(),
		json!({"qid": "Q1", "alpha_2": "AQ", "alpha_3": "ATA"})
	);
}

#[test]
fn dissolved_excluded() {
	let dissolved = with(
		&bare("Q15180", "SU", "SUN"),
		&[("dissolved", "1991-12-26T00:00:00Z")],
	);

	assert_eq!(parsed(&[dissolved, france()]).len(), 1);
}

#[test]
fn ended_code_excluded_current_code_kept() {
	let base = bare("Q836", "BU", "MMR");
	let current = bare("Q836", "MM", "MMR");

	let row_list = parsed(&[
		with(&base, &[("codeEnd", "1989-12-05T00:00:00Z")]),
		with(&current, &[]),
	]);

	assert_eq!(row_list.len(), 1);
	assert_eq!(row_list[0].alpha_2, "MM");
}

#[test]
fn without_alpha_3_skipped() {
	let eurozone = binding(&[("item", &entity("Q8268")), ("alpha2", "EZ")]);

	assert_eq!(parsed(&[eurozone]), Vec::<WikidataRow>::new());
}

#[test]
fn entry_without_alpha_3_listed_dropped() {
	let eurozone = binding(&[("item", &entity("Q8268")), ("alpha2", "EZ")]);
	let lost = binding(&[("item", &entity("Q1246")), ("alpha2", "XK")]);
	let other = binding(&[("item", &entity("Q16")), ("alpha2", "CA")]);

	let parsed = parse_wikidata(&body(&[eurozone, lost, other, france()])).unwrap();

	assert_eq!(parsed.row_list.len(), 1);
	assert_eq!(parsed.dropped_list, vec!["CA".to_owned(), "XK".to_owned()]);
}

#[test]
fn two_tld_kept() {
	let base = bare("Q403", "RS", "SRB");

	let row_list = parsed(&[
		with(&base, &[("tld", ".rs")]),
		with(&base, &[("tld", ".\u{441}\u{440}\u{431}")]),
	]);

	assert_eq!(
		row_list[0].tld,
		vec![".rs".to_owned(), ".\u{441}\u{440}\u{431}".to_owned()]
	);
}

#[test]
fn several_value_takes_first_in_order() {
	let base = bare("Q29", "ES", "ESP");

	let row_list = parsed(&[
		with(&base, &[("ioc", "SPA")]),
		with(&base, &[("ioc", "ESP")]),
	]);

	assert_eq!(row_list[0].ioc.as_deref(), Some("ESP"));
	assert_eq!(row_list[0].ambiguous, vec!["ioc".to_owned()]);
}

#[test]
fn ambiguous_field_recorded() {
	let base = bare("Q43", "TR", "TUR");

	let row_list = parsed(&[
		with(&base, &[("phone", "+90"), ("vehicle", "TR")]),
		with(&base, &[("phone", "+36"), ("vehicle", "TR")]),
	]);

	assert_eq!(row_list[0].phone.as_deref(), Some("+36"));
	assert_eq!(row_list[0].ambiguous, vec!["phone".to_owned()]);
}

#[test]
fn population_tie_compared_as_number() {
	let base = bare("Q228", "AD", "AND");

	let row_list = parsed(&[
		with(
			&base,
			&[
				("population", "9000"),
				("populationTime", "2024-01-01T00:00:00Z"),
			],
		),
		with(
			&base,
			&[
				("population", "10000"),
				("populationTime", "2024-01-01T00:00:00Z"),
			],
		),
	]);

	assert_eq!(row_list[0].population, Some(10_000));
	assert_eq!(row_list[0].ambiguous, vec!["population".to_owned()]);
}

#[test]
fn population_series_not_ambiguous() {
	let base = bare("Q228", "AD", "AND");

	let row_list = parsed(&[
		with(
			&base,
			&[
				("population", "9000"),
				("populationTime", "2023-01-01T00:00:00Z"),
			],
		),
		with(
			&base,
			&[
				("population", "10000"),
				("populationTime", "2024-01-01T00:00:00Z"),
			],
		),
	]);

	assert_eq!(row_list[0].ambiguous, Vec::<String>::new());
}

#[test]
fn latest_population_with_its_year() {
	let base = bare("Q5785", "BM", "BMU");

	let row_list = parsed(&[
		with(
			&base,
			&[
				("population", "64055"),
				("populationTime", "2024-01-01T00:00:00Z"),
			],
		),
		with(
			&base,
			&[
				("population", "70000"),
				("populationTime", "2013-01-01T00:00:00Z"),
			],
		),
	]);

	assert_eq!(row_list[0].population, Some(64_055));
	assert_eq!(row_list[0].population_year, Some(2024));
}

#[test]
fn unparsable_population_absent() {
	let row_list = parsed(&[
		with(
			&bare("Q1", "AD", "AND"),
			&[
				("population", "many"),
				("populationTime", "2024-01-01T00:00:00Z"),
			],
		),
		with(
			&bare("Q2", "AE", "ARE"),
			&[("population", "5"), ("populationTime", "t2024")],
		),
		with(
			&bare("Q3", "AF", "AFG"),
			&[("populationTime", "2024-01-01T00:00:00Z")],
		),
	]);

	assert_eq!(row_list[0].population, None);
	assert_eq!(row_list[1].population_year, None);
	assert_eq!(row_list[2].population, None);
}

#[test]
fn largest_area_in_tenth_of_square_kilometre() {
	let base = bare("Q225", "BA", "BIH");

	let row_list = parsed(&[
		with(
			&base,
			&[("area", "10000000"), ("areaTime", "2019-01-01T00:00:00Z")],
		),
		with(
			&base,
			&[
				("area", "51209200000"),
				("areaTime", "2019-01-01T00:00:00Z"),
			],
		),
	]);

	assert_eq!(row_list[0].area_tenth, Some(512_092));
	assert_eq!(row_list[0].ambiguous, vec!["area_tenth".to_owned()]);
}

#[test]
fn area_year_from_point_in_time() {
	let base = bare("Q225", "BA", "BIH");

	let row_list = parsed(&[
		with(
			&base,
			&[
				("area", "51209200000"),
				("areaTime", "2018-06-01T00:00:00Z"),
			],
		),
		with(
			&base,
			&[
				("area", "51209200000"),
				("areaTime", "2021-01-01T00:00:00Z"),
			],
		),
	]);

	assert_eq!(row_list[0].area_tenth, Some(512_092));
	assert_eq!(row_list[0].area_year, Some(2021));
	assert_eq!(row_list[0].ambiguous, Vec::<String>::new());
}

#[test]
fn area_without_point_in_time_ambiguous() {
	let row_list = parsed(&[with(
		&bare("Q1246", "XK", "XKS"),
		&[("area", "10909000000")],
	)]);

	assert_eq!(row_list[0].area_tenth, Some(109_090));
	assert_eq!(row_list[0].area_year, None);
	assert_eq!(row_list[0].ambiguous, vec!["area_year".to_owned()]);
}

#[test]
fn vatican_area_keeps_tenth() {
	let row_list = parsed(&[with(&bare("Q237", "VA", "VAT"), &[("area", "440000")])]);

	assert_eq!(row_list[0].area_tenth, Some(4));
}

#[test]
fn reserved_code_excluded() {
	let row_list = parsed(&[
		with(&bare("Q3405693", "CQ", "CRQ"), &[]),
		with(&bare("Q31890709", "AC", "ASC"), &[]),
	]);

	assert_eq!(row_list, Vec::<WikidataRow>::new());
}

#[test]
fn kosovo_kept() {
	let row_list = parsed(&[with(&bare("Q1246", "XK", "XKX"), &[])]);

	assert_eq!(row_list[0].alpha_3, "XKX");
}

#[test]
fn duplicate_alpha_3_refused() {
	let body = body(&[
		with(&bare("Q29999", "NL", "NLD"), &[]),
		with(&bare("Q27561", "BQ", "NLD"), &[]),
	]);

	let error = parse_wikidata(&body).unwrap_err();

	assert_eq!(error, Error::DuplicateAlpha3("NLD".to_owned()));
	assert_eq!(error.to_string(), "wikidata: NLD on several items");
}

#[test]
fn driving_side_from_item() {
	let left = entity("Q11920728");
	let other = entity("Q1");

	let row_list = parsed(&[
		with(&bare("Q145", "GB", "GBR"), &[("driving", &left)]),
		with(&bare("Q30", "US", "USA"), &[("driving", &other)]),
	]);

	assert_eq!(row_list[0].driving, Some(Driving::Left));
	assert_eq!(row_list[1].driving, None);
}

#[test]
fn rows_sorted_by_alpha_3() {
	let row_list = parsed(&[
		with(&bare("Q30", "US", "USA"), &[]),
		with(&bare("Q1000", "GA", "GAB"), &[]),
	]);

	assert_eq!(row_list[0].alpha_3, "GAB");
	assert_eq!(row_list[1].alpha_3, "USA");
}

#[test]
fn url_asks_json_and_carries_query() {
	let url = wikidata_url();

	assert!(url.starts_with("https://query.wikidata.org/sparql?format=json&query=SELECT%20"));
	assert!(url.contains("P297"));
	assert!(url.contains("P576"));
	assert!(url.contains("P582"));
	assert!(url.contains("areaTime"));
}

#[test]
fn snapshot_dated_and_sourced() {
	let fake = FakeTransport::new();
	fake.respond(&wikidata_url(), Ok(body(&[france()])));

	let wikidata = wikidata_snapshot(&fake, &clock()).unwrap();

	let snapshot = wikidata.snapshot;
	assert_eq!(wikidata.dropped_list, Vec::<String>::new());
	assert_eq!(snapshot.fetched, "2026-12-09");
	assert_eq!(snapshot.source, "https://query.wikidata.org/sparql");
	assert_eq!(snapshot.row_list.len(), 1);
}

#[test]
fn unreachable_is_fetch_error() {
	let error = wikidata_snapshot(&FakeTransport::new(), &clock()).unwrap_err();

	assert!(matches!(error, Error::Fetch(_)));
}

#[test]
fn malformed_fetched_body_is_decode_error() {
	let fake = FakeTransport::new();
	fake.respond(&wikidata_url(), Ok(b"<html>".to_vec()));

	let error = wikidata_snapshot(&fake, &clock()).unwrap_err();

	assert!(error.to_string().starts_with("wikidata: bad body: "));
}

#[test]
fn malformed_body_is_decode_error() {
	let error = parse_wikidata(b"<html>").unwrap_err();

	assert!(error.to_string().starts_with("wikidata: bad body: "));
}
