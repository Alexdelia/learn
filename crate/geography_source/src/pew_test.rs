use jiff::civil::date;
use jiff::tz::TimeZone;
use test_support::FakeClock;

use crate::pew::{PEW, PEW_URL, PewSnapshot, pew_snapshot};
use crate::pew_row::PewRow;
use crate::religion_group::ReligionGroup;
use crate::snapshot::snapshot_path;
use crate::wikidata_row::WikidataRow;

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 12, 9)
			.at(0, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn wikidata() -> Vec<WikidataRow> {
	[
		("FRA", "France"),
		("COG", "Republic of the Congo"),
		("ATA", ""),
	]
	.iter()
	.map(|&(alpha_3, label)| WikidataRow {
		alpha_3: alpha_3.to_owned(),
		label: Some(label.to_owned()).filter(|text| !text.is_empty()),
		..WikidataRow::default()
	})
	.collect()
}

fn parsed(csv: &str) -> PewSnapshot {
	pew_snapshot(csv, &clock(), &wikidata()).unwrap()
}

fn row(alpha_3: &str, year: u16, group: ReligionGroup, share: u16) -> PewRow {
	PewRow {
		alpha_3: alpha_3.to_owned(),
		year,
		group,
		share,
	}
}

fn pew_error(csv: &str) -> String {
	pew_snapshot(csv, &clock(), &wikidata())
		.unwrap_err()
		.to_string()
		.strip_prefix("Pew CSV: ")
		.unwrap()
		.to_owned()
}

#[test]
fn groups_mapped() {
	let csv = "Country,Year,Christians,Folk Religions\nFrance,2020,46.46761,0.04\n";

	assert_eq!(
		parsed(csv).snapshot.row_list,
		vec![
			row("FRA", 2020, ReligionGroup::Christian, 465),
			row("FRA", 2020, ReligionGroup::Other, 0),
		]
	);
}

#[test]
fn shares_sum_to_hundred() {
	let csv = "Country,Year,Christians,Muslims,Jews\nFrance,2020,33.35,33.35,33.30\n";

	let share_list: Vec<u16> = parsed(csv)
		.snapshot
		.row_list
		.iter()
		.map(|found| found.share)
		.collect();

	assert_eq!(share_list, vec![334, 333, 333]);
}

#[test]
fn other_column_ignored() {
	let csv = "Region,Country,Year,Total,Jews\nEurope,France,2020,100,0.69169\n";

	assert_eq!(
		parsed(csv).snapshot.row_list,
		vec![row("FRA", 2020, ReligionGroup::Jewish, 7)]
	);
}

#[test]
fn alias_matches_pew_name() {
	let csv = "Country,Year,Muslims\n\"Congo, Republic\",2020,1.4647\n";

	assert_eq!(parsed(csv).snapshot.row_list[0].alpha_3, "COG");
}

#[test]
fn unmatched_listed_once() {
	let csv = "Country,Year,Hindus\nChannel Islands,2010,0.1\nChannel Islands,2020,0.1\n";

	let table = parsed(csv);

	assert_eq!(table.snapshot.row_list, Vec::<PewRow>::new());
	assert_eq!(table.unmatched_list, vec!["Channel Islands".to_owned()]);
}

#[test]
fn rows_sorted_by_alpha_3_year_group() {
	let csv = "Country,Year,Unaffiliated,Christians\n\
		France,2020,42.6,46.5\n\
		\"Congo, Republic\",2020,5.2,92.2\n\
		France,2010,34.5,57.1\n";

	let alpha_year_list: Vec<(String, u16, ReligionGroup)> = parsed(csv)
		.snapshot
		.row_list
		.into_iter()
		.map(|found| (found.alpha_3, found.year, found.group))
		.collect();

	assert_eq!(
		alpha_year_list,
		vec![
			("COG".to_owned(), 2020, ReligionGroup::Christian),
			("COG".to_owned(), 2020, ReligionGroup::Unaffiliated),
			("FRA".to_owned(), 2010, ReligionGroup::Christian),
			("FRA".to_owned(), 2010, ReligionGroup::Unaffiliated),
			("FRA".to_owned(), 2020, ReligionGroup::Christian),
			("FRA".to_owned(), 2020, ReligionGroup::Unaffiliated),
		]
	);
}

#[test]
fn snapshot_dated_and_sourced() {
	let snapshot = parsed("Country,Year\n").snapshot;

	assert_eq!(snapshot.fetched, "2026-12-09");
	assert_eq!(snapshot.source, PEW_URL);
	assert!(PEW_URL.starts_with("https://www.pewresearch.org/"));
	assert_eq!(snapshot_path(PEW), "source/pew.json");
}

#[test]
fn missing_column_refused() {
	assert_eq!(pew_error("Year,Christians\n2020,1\n"), "no Country column");
	assert_eq!(
		pew_error("Country,Christians\nFrance,1\n"),
		"no Year column"
	);
}

#[test]
fn bad_year_refused() {
	assert_eq!(
		pew_error("Country,Year,Jews\nFrance,MMXX,1\n"),
		"France: bad year MMXX"
	);
}

#[test]
fn bad_share_refused() {
	assert_eq!(
		pew_error("Country,Year,Jews\nFrance,2020,< 0.1\n"),
		"France 2020: bad share < 0.1"
	);
	assert_eq!(
		pew_error("Country,Year,Jews\nFrance,2020,7000\n"),
		"France 2020: bad share 7000"
	);
}

#[test]
fn ragged_csv_refused() {
	assert!(pew_error("Country,Year,Jews\nFrance,2020\n").contains("record 1"));
}

#[test]
fn empty_file_refused() {
	assert_eq!(pew_error(""), "no Country column");
}
