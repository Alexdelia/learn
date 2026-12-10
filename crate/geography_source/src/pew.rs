extern crate alloc;

use alloc::collections::BTreeMap;

use clock::Clock;
use csv::{ReaderBuilder, StringRecord};
use geography::ReligionGroup;

use crate::decimal::scaled;
use crate::error::Error;
use crate::largest_remainder::largest_remainder;
use crate::pew_alias::pew_alias;
use crate::pew_column_group::pew_column_group;
use crate::pew_row::PewRow;
use crate::snapshot::Snapshot;
use crate::wikidata_row::WikidataRow;

pub const PEW: &str = "pew";
pub const PEW_URL: &str =
	"https://www.pewresearch.org/religion/feature/religious-composition-by-country-2010-2020/";
const COUNTRY: &str = "Country";
const YEAR: &str = "Year";
const PRECISE_EXPONENT: i8 = 6;
const PRECISE_PER_TENTH: u64 = 100_000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PewSnapshot {
	pub snapshot: Snapshot<PewRow>,
	pub unmatched_list: Vec<String>,
}

struct Column {
	country: usize,
	group_list: Vec<(usize, ReligionGroup)>,
	year: usize,
}

pub fn pew_snapshot(
	csv: &str,
	clock: &dyn Clock,
	wikidata_row_list: &[WikidataRow],
) -> Result<PewSnapshot, Error> {
	let mut record_list = ReaderBuilder::new()
		.has_headers(false)
		.from_reader(csv.as_bytes())
		.into_records();
	let header = record_list.next().and_then(Result::ok).unwrap_or_default();
	let column = column(&header)?;
	let alpha_3_by_label = alpha_3_by_label(wikidata_row_list);
	let mut row_list = Vec::new();
	let mut unmatched_list = Vec::new();
	for result in record_list {
		let record = result.map_err(|error| Error::Pew(error.to_string()))?;
		let country = record.get(column.country).unwrap_or_default();
		match alpha_3_of(country, &alpha_3_by_label) {
			Some(alpha_3) => row_list.extend(record_row_list(&record, &column, &alpha_3)?),
			None => unmatched_list.push(country.to_owned()),
		}
	}
	row_list.sort_unstable_by(|left, right| {
		(&left.alpha_3, left.year, left.group).cmp(&(&right.alpha_3, right.year, right.group))
	});
	unmatched_list.sort_unstable();
	unmatched_list.dedup();
	Ok(PewSnapshot {
		snapshot: Snapshot::new(PEW_URL, clock, row_list),
		unmatched_list,
	})
}

fn column(header: &StringRecord) -> Result<Column, Error> {
	let position = |name: &str| {
		header
			.iter()
			.position(|found| found == name)
			.ok_or_else(|| Error::Pew(format!("no {name} column")))
	};
	Ok(Column {
		country: position(COUNTRY)?,
		group_list: header
			.iter()
			.enumerate()
			.filter_map(|(index, name)| pew_column_group(name).map(|group| (index, group)))
			.collect(),
		year: position(YEAR)?,
	})
}

fn alpha_3_by_label(wikidata_row_list: &[WikidataRow]) -> BTreeMap<&str, &str> {
	wikidata_row_list
		.iter()
		.filter_map(|row| Some((row.label.as_deref()?, row.alpha_3.as_str())))
		.collect()
}

fn alpha_3_of(country: &str, alpha_3_by_label: &BTreeMap<&str, &str>) -> Option<String> {
	pew_alias(country)
		.or_else(|| alpha_3_by_label.get(country).copied())
		.map(str::to_owned)
}

fn record_row_list(
	record: &StringRecord,
	column: &Column,
	alpha_3: &str,
) -> Result<Vec<PewRow>, Error> {
	let country = record.get(column.country).unwrap_or_default();
	let year_text = record.get(column.year).unwrap_or_default();
	let year: u16 = year_text
		.parse()
		.map_err(|_invalid| Error::Pew(format!("{country}: bad year {year_text}")))?;
	let share_text_list: Vec<&str> = column
		.group_list
		.iter()
		.map(|&(index, _group)| record.get(index).unwrap_or_default())
		.collect();
	let precise_list = share_text_list
		.iter()
		.map(|text| scaled(text, PRECISE_EXPONENT).ok_or_else(|| bad_share(country, year, text)))
		.collect::<Result<Vec<u64>, Error>>()?;
	column
		.group_list
		.iter()
		.zip(share_text_list)
		.zip(largest_remainder(&precise_list, PRECISE_PER_TENTH))
		.map(|((&(_index, group), text), tenth)| {
			Ok(PewRow {
				alpha_3: alpha_3.to_owned(),
				group,
				share: u16::try_from(tenth).map_err(|_overflow| bad_share(country, year, text))?,
				year,
			})
		})
		.collect()
}

fn bad_share(country: &str, year: u16, text: &str) -> Error {
	Error::Pew(format!("{country} {year}: bad share {text}"))
}
