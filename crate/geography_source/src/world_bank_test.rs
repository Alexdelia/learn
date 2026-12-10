use jiff::civil::date;
use jiff::tz::TimeZone;
use serde_json::{Value, json};
use test_support::{FakeClock, FakeTransport};

use crate::error::Error;
use crate::snapshot::snapshot_path;
use crate::wikidata_row::WikidataRow;
use crate::world_bank::{WORLD_BANK, WORLD_BANK_AREA, WORLD_BANK_POPULATION, world_bank_snapshot};
use crate::world_bank_page::indicator_url;
use crate::world_bank_row::WorldBankRow;

const POPULATION: &str = WORLD_BANK_POPULATION;
const AREA: &str = WORLD_BANK_AREA;

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 12, 9)
			.at(0, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn wikidata(alpha_3_list: &[&str]) -> Vec<WikidataRow> {
	alpha_3_list
		.iter()
		.map(|alpha_3| WikidataRow {
			alpha_3: (*alpha_3).to_owned(),
			..WikidataRow::default()
		})
		.collect()
}

fn record(alpha_3: &str, year: &str, value: &Value) -> Value {
	json!({"countryiso3code": alpha_3, "date": year, "value": value})
}

fn page(page: u32, page_total: u32, record_list: &[Value]) -> Vec<u8> {
	json!([{"page": page, "pages": page_total}, record_list])
		.to_string()
		.into_bytes()
}

fn respond(fake: &FakeTransport, indicator: &str, record_list: &[Value]) {
	fake.respond(
		&indicator_url(indicator, 2026, 1),
		Ok(page(1, 1, record_list)),
	);
}

fn snapshot(fake: &FakeTransport, alpha_3_list: &[&str]) -> Vec<WorldBankRow> {
	world_bank_snapshot(fake, &clock(), &wikidata(alpha_3_list))
		.unwrap()
		.row_list
}

#[test]
fn url_covers_last_ten_years() {
	assert_eq!(
		indicator_url(POPULATION, 2026, 2),
		"https://api.worldbank.org/v2/country/all/indicator/SP.POP.TOTL?format=json&per_page=20000&date=2016:2026&page=2"
	);
}

#[test]
fn latest_non_null_year() {
	let fake = FakeTransport::new();
	respond(
		&fake,
		POPULATION,
		&[
			record("FRA", "2024", &Value::Null),
			record("FRA", "2023", &json!(68_372_286_u64)),
			record("FRA", "2022", &json!(68_184_457_u64)),
		],
	);
	respond(
		&fake,
		AREA,
		&[
			record("FRA", "2023", &json!(606_410_u64)),
			record("FRA", "2024", &json!(606_410_u64)),
		],
	);

	assert_eq!(
		snapshot(&fake, &["FRA"]),
		vec![WorldBankRow {
			alpha_3: "FRA".to_owned(),
			area_tenth: Some(6_064_100),
			area_year: Some(2024),
			population: Some(68_372_286),
			population_year: Some(2023),
		}]
	);
}

#[test]
fn aggregates_skipped() {
	let fake = FakeTransport::new();
	respond(
		&fake,
		POPULATION,
		&[
			record("AFE", "2024", &json!(788_844_284_u64)),
			record("FRA", "2024", &json!(1_u64)),
		],
	);
	respond(&fake, AREA, &[]);

	let row_list = snapshot(&fake, &["FRA"]);

	assert_eq!(row_list.len(), 1);
	assert_eq!(row_list[0].alpha_3, "FRA");
}

#[test]
fn country_without_any_value_skipped() {
	let fake = FakeTransport::new();
	respond(&fake, POPULATION, &[record("FRA", "2024", &json!(1_u64))]);
	respond(&fake, AREA, &[]);

	assert_eq!(snapshot(&fake, &["DEU", "FRA"]).len(), 1);
}

#[test]
fn fractional_area_kept_in_tenth() {
	let fake = FakeTransport::new();
	respond(&fake, POPULATION, &[]);
	respond(&fake, AREA, &[record("MCO", "2024", &json!(74.96_f64))]);

	assert_eq!(snapshot(&fake, &["MCO"])[0].area_tenth, Some(750));
}

#[test]
fn unparsable_year_or_value_skipped() {
	let fake = FakeTransport::new();
	respond(
		&fake,
		POPULATION,
		&[
			record("FRA", "MRV", &json!(5_u64)),
			record("FRA", "2020", &json!(-1_i64)),
		],
	);
	respond(&fake, AREA, &[record("FRA", "2020", &json!(2_u64))]);

	assert_eq!(snapshot(&fake, &["FRA"])[0].population, None);
}

#[test]
fn every_page_read() {
	let fake = FakeTransport::new();
	fake.respond(
		&indicator_url(POPULATION, 2026, 1),
		Ok(page(1, 2, &[record("FRA", "2022", &json!(1_u64))])),
	);
	fake.respond(
		&indicator_url(POPULATION, 2026, 2),
		Ok(page(2, 2, &[record("FRA", "2023", &json!(2_u64))])),
	);
	respond(&fake, AREA, &[]);

	assert_eq!(snapshot(&fake, &["FRA"])[0].population_year, Some(2023));
}

#[test]
fn empty_data_page_has_no_row() {
	let fake = FakeTransport::new();
	fake.respond(
		&indicator_url(POPULATION, 2026, 1),
		Ok(br#"[{"page":1,"pages":0},null]"#.to_vec()),
	);
	respond(&fake, AREA, &[]);

	assert_eq!(snapshot(&fake, &["FRA"]), Vec::<WorldBankRow>::new());
}

#[test]
fn snapshot_dated_and_sourced() {
	let fake = FakeTransport::new();
	respond(&fake, POPULATION, &[]);
	respond(&fake, AREA, &[]);

	let snapshot = world_bank_snapshot(&fake, &clock(), &[]).unwrap();

	assert_eq!(snapshot.fetched, "2026-12-09");
	assert_eq!(snapshot_path(WORLD_BANK), "source/world_bank.json");
	assert_eq!(
		snapshot.source,
		"https://api.worldbank.org/v2/country/all/indicator/SP.POP.TOTL, https://api.worldbank.org/v2/country/all/indicator/AG.SRF.TOTL.K2"
	);
}

#[test]
fn unreachable_is_fetch_error() {
	let error = world_bank_snapshot(&FakeTransport::new(), &clock(), &[]).unwrap_err();

	assert!(matches!(error, Error::Fetch(_)));
}

#[test]
fn unreachable_area_is_fetch_error() {
	let fake = FakeTransport::new();
	respond(&fake, POPULATION, &[]);

	let error = world_bank_snapshot(&fake, &clock(), &[]).unwrap_err();

	assert!(error.to_string().contains("AG.SRF.TOTL.K2"));
}

#[test]
fn malformed_page_is_decode_error() {
	let fake = FakeTransport::new();
	fake.respond(
		&indicator_url(POPULATION, 2026, 1),
		Ok(br#"[{"message":[{"id":"120"}]}]"#.to_vec()),
	);

	let error = world_bank_snapshot(&fake, &clock(), &[]).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("World Bank indicator page: bad body: ")
	);
}

#[test]
fn kosovo_row_kept_through_alias() {
	let fake = FakeTransport::new();
	respond(
		&fake,
		POPULATION,
		&[record("XKX", "2024", &json!(1_756_374_u64))],
	);
	respond(&fake, AREA, &[record("XKX", "2022", &json!(10_887_u64))]);

	assert_eq!(
		snapshot(&fake, &["XKS"]),
		vec![WorldBankRow {
			alpha_3: "XKX".to_owned(),
			area_tenth: Some(108_870),
			area_year: Some(2022),
			population: Some(1_756_374),
			population_year: Some(2024),
		}]
	);
}
