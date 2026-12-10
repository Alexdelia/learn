use std::ffi::OsString;
use std::fs;
use std::io::Write as _;
use std::path::Path;

use geography_source::{
	NATURAL_EARTH_URL, WORLD_BANK_AREA, WORLD_BANK_POPULATION, indicator_url, wikidata_url,
};
use serde_json::{Value, json};
use test_support::FakeTransport;

use crate::command::run;
use crate::test_support::{ClosedWriter, Idle};

const WIKIDATA_SNAPSHOT: &str = "geography/source/wikidata.json";

fn source(root: &Path, transport: &FakeTransport, argument: &[&str]) -> Result<String, String> {
	let idle = Idle::new();
	let argument_list: Vec<OsString> = ["learn", "source"]
		.iter()
		.chain(argument)
		.map(OsString::from)
		.collect();
	let mut out = Vec::new();
	run(argument_list, &idle.world(root, transport), &mut out)
		.map(|()| String::from_utf8(out).unwrap())
		.map_err(|error| error.to_string())
}

fn wikidata_body() -> Vec<u8> {
	let term = |value: &str| json!({"type": "literal", "value": value});
	json!({"results": {"bindings": [
		{"item": term("http://www.wikidata.org/entity/Q142"), "alpha2": term("FR"), "alpha3": term("FRA"), "label": term("France")},
		{"item": term("http://www.wikidata.org/entity/Q30"), "alpha2": term("US"), "alpha3": term("USA"), "label": term("United States")},
	]}})
	.to_string()
	.into_bytes()
}

fn world_bank_page(record_list: &Value) -> Vec<u8> {
	json!([{"page": 1, "pages": 1}, record_list])
		.to_string()
		.into_bytes()
}

fn write_wikidata_snapshot(root: &Path) {
	let transport = FakeTransport::new();
	transport.respond(&wikidata_url(), Ok(wikidata_body()));
	drop(source(root, &transport, &["wikidata"]).unwrap());
}

fn block_source_dir(root: &Path) {
	fs::create_dir_all(root.join("geography")).unwrap();
	fs::write(root.join("geography/source"), b"").unwrap();
}

fn read_json(root: &Path, relative: &str) -> Value {
	serde_json::from_str(&fs::read_to_string(root.join(relative)).unwrap()).unwrap()
}

#[test]
fn writes_snapshot_with_fetch_date() {
	let directory = tempfile::tempdir().unwrap();
	let transport = FakeTransport::new();
	transport.respond(&wikidata_url(), Ok(wikidata_body()));

	let out = source(directory.path(), &transport, &["wikidata"]).unwrap();

	assert_eq!(out, "wrote 2 rows to geography/source/wikidata.json\n");
	let snapshot = read_json(directory.path(), WIKIDATA_SNAPSHOT);
	assert_eq!(snapshot["fetched"], "2026-12-09");
	assert_eq!(snapshot["source"], "https://query.wikidata.org/sparql");
	assert_eq!(snapshot["row_list"][0]["alpha_3"], "FRA");
}

#[test]
fn dropped_alpha_2_printed() {
	let directory = tempfile::tempdir().unwrap();
	let term = |value: &str| json!({"type": "literal", "value": value});
	let body = json!({"results": {"bindings": [
		{"item": term("http://www.wikidata.org/entity/Q142"), "alpha2": term("FR"), "alpha3": term("FRA")},
		{"item": term("http://www.wikidata.org/entity/Q1246"), "alpha2": term("XK")},
		{"item": term("http://www.wikidata.org/entity/Q16"), "alpha2": term("CA")},
	]}});
	let transport = FakeTransport::new();
	transport.respond(&wikidata_url(), Ok(body.to_string().into_bytes()));

	let out = source(directory.path(), &transport, &["wikidata"]).unwrap();

	assert_eq!(
		out,
		"wrote 1 rows to geography/source/wikidata.json\ndropped without alpha-3: CA, XK\n"
	);
}

#[test]
fn wikidata_fetch_failure_is_error() {
	let directory = tempfile::tempdir().unwrap();

	let error = source(directory.path(), &FakeTransport::new(), &["wikidata"]).unwrap_err();

	assert!(error.contains("query.wikidata.org"));
}

#[test]
fn wikidata_write_failure_is_error() {
	let directory = tempfile::tempdir().unwrap();
	block_source_dir(directory.path());
	let transport = FakeTransport::new();
	transport.respond(&wikidata_url(), Ok(wikidata_body()));

	let error = source(directory.path(), &transport, &["wikidata"]).unwrap_err();

	assert!(error.contains("geography/source"));
}

#[test]
fn world_bank_keeps_wikidata_countries() {
	let directory = tempfile::tempdir().unwrap();
	write_wikidata_snapshot(directory.path());
	let transport = FakeTransport::new();
	let population = json!([
		{"countryiso3code": "FRA", "date": "2024", "value": 68_551_653_u64},
		{"countryiso3code": "AFE", "date": "2024", "value": 1_u64},
	]);
	transport.respond(
		&indicator_url(WORLD_BANK_POPULATION, 2026, 1),
		Ok(world_bank_page(&population)),
	);
	transport.respond(
		&indicator_url(WORLD_BANK_AREA, 2026, 1),
		Ok(world_bank_page(&json!([]))),
	);

	let out = source(directory.path(), &transport, &["world-bank"]).unwrap();

	assert_eq!(out, "wrote 1 rows to geography/source/world_bank.json\n");
	let snapshot = read_json(directory.path(), "geography/source/world_bank.json");
	assert_eq!(
		snapshot["row_list"],
		json!([{"alpha_3": "FRA", "population": 68_551_653_u64, "population_year": 2024_u16}])
	);
}

#[test]
fn world_bank_without_wikidata_snapshot_is_error() {
	let directory = tempfile::tempdir().unwrap();

	let error = source(directory.path(), &FakeTransport::new(), &["world-bank"]).unwrap_err();

	assert!(error.contains("wikidata.json"));
}

#[test]
fn world_bank_fetch_failure_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_wikidata_snapshot(directory.path());

	let error = source(directory.path(), &FakeTransport::new(), &["world-bank"]).unwrap_err();

	assert!(error.contains("api.worldbank.org"));
}

#[test]
fn world_bank_write_failure_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_wikidata_snapshot(directory.path());
	fs::create_dir_all(directory.path().join("geography/source/world_bank.json")).unwrap();
	let transport = FakeTransport::new();
	for indicator in [WORLD_BANK_POPULATION, WORLD_BANK_AREA] {
		transport.respond(
			&indicator_url(indicator, 2026, 1),
			Ok(world_bank_page(&json!([]))),
		);
	}

	let error = source(directory.path(), &transport, &["world-bank"]).unwrap_err();

	assert!(error.contains("world_bank.json"));
}

#[test]
fn natural_earth_fetch_failure_is_error() {
	let directory = tempfile::tempdir().unwrap();

	let error = source(directory.path(), &FakeTransport::new(), &["natural-earth"]).unwrap_err();

	assert!(error.contains("natural-earth-vector"));
}

#[test]
fn natural_earth_downloaded_to_cache() {
	let directory = tempfile::tempdir().unwrap();
	let transport = FakeTransport::new();
	transport.respond(NATURAL_EARTH_URL, Ok(b"{}".to_vec()));

	let out = source(directory.path(), &transport, &["natural-earth"]).unwrap();

	assert_eq!(
		out,
		"wrote 2 bytes to .cache/natural-earth/ne_10m_admin_0_map_units.geojson\n"
	);
	assert!(
		directory
			.path()
			.join(".cache/natural-earth/ne_10m_admin_0_map_units.geojson")
			.is_file()
	);
}

#[test]
fn pew_csv_matched_to_wikidata() {
	let directory = tempfile::tempdir().unwrap();
	write_wikidata_snapshot(directory.path());
	fs::write(
		directory.path().join("pew.csv"),
		"Country,Year,Christians\nFrance,2020,46.46761\nChannel Islands,2020,80\n",
	)
	.unwrap();

	let out = source(directory.path(), &FakeTransport::new(), &["pew", "pew.csv"]).unwrap();

	assert_eq!(
		out,
		"wrote 1 rows to geography/source/pew.json\nnot matched to an entry: Channel Islands\n"
	);
	let snapshot = read_json(directory.path(), "geography/source/pew.json");
	assert_eq!(
		snapshot["row_list"],
		json!([{"alpha_3": "FRA", "group": "christian", "share": 465_u16, "year": 2020_u16}])
	);
	assert_eq!(
		snapshot["source"],
		"https://www.pewresearch.org/religion/feature/religious-composition-by-country-2010-2020/"
	);
}

#[test]
fn pew_every_name_matched_prints_one_line() {
	let directory = tempfile::tempdir().unwrap();
	write_wikidata_snapshot(directory.path());
	fs::write(
		directory.path().join("pew.csv"),
		"Country,Year,Jews\nFrance,2020,0.7\n",
	)
	.unwrap();

	let out = source(directory.path(), &FakeTransport::new(), &["pew", "pew.csv"]).unwrap();

	assert_eq!(out, "wrote 1 rows to geography/source/pew.json\n");
}

#[test]
fn pew_missing_csv_is_error() {
	let directory = tempfile::tempdir().unwrap();

	let error = source(
		directory.path(),
		&FakeTransport::new(),
		&["pew", "absent.csv"],
	)
	.unwrap_err();

	assert!(error.contains("absent.csv"));
}

#[test]
fn pew_without_wikidata_snapshot_is_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::write(directory.path().join("pew.csv"), "Country,Year\n").unwrap();

	let error = source(directory.path(), &FakeTransport::new(), &["pew", "pew.csv"]).unwrap_err();

	assert!(error.contains("wikidata.json"));
}

#[test]
fn pew_bad_csv_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_wikidata_snapshot(directory.path());
	fs::write(directory.path().join("pew.csv"), "Year\n2020\n").unwrap();

	let error = source(directory.path(), &FakeTransport::new(), &["pew", "pew.csv"]).unwrap_err();

	assert_eq!(error, "Pew CSV: no Country column");
}

#[test]
fn pew_write_failure_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_wikidata_snapshot(directory.path());
	fs::create_dir_all(directory.path().join("geography/source/pew.json")).unwrap();
	fs::write(directory.path().join("pew.csv"), "Country,Year\n").unwrap();

	let error = source(directory.path(), &FakeTransport::new(), &["pew", "pew.csv"]).unwrap_err();

	assert!(error.contains("pew.json"));
}

#[test]
fn report_write_failure_is_error() {
	let directory = tempfile::tempdir().unwrap();
	let transport = FakeTransport::new();
	transport.respond(NATURAL_EARTH_URL, Ok(b"{}".to_vec()));
	let idle = Idle::new();
	let argument_list: Vec<OsString> = ["learn", "source", "natural-earth"]
		.iter()
		.map(OsString::from)
		.collect();

	let error = run(
		argument_list,
		&idle.world(directory.path(), &transport),
		&mut ClosedWriter,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "closed");
}

#[test]
fn closed_writer_flushes() {
	ClosedWriter.flush().unwrap();
}

#[test]
fn user_transport_never_used() {
	let directory = tempfile::tempdir().unwrap();
	let idle = Idle::new();
	let transport = FakeTransport::new();
	transport.respond(NATURAL_EARTH_URL, Ok(b"{}".to_vec()));
	let argument_list: Vec<OsString> = ["learn", "source", "natural-earth"]
		.iter()
		.map(OsString::from)
		.collect();

	run(
		argument_list,
		&idle.world(directory.path(), &transport),
		&mut Vec::new(),
	)
	.unwrap();

	assert_eq!(idle.user_transport().request_list(), Vec::new());
}
