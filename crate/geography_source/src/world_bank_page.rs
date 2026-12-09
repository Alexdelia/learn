extern crate alloc;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Number;
use transport::Transport;

use crate::decimal::scaled;
use crate::error::Error;

const INDICATOR_PAGE: &str = "World Bank indicator page";
const PAGE_SIZE: u32 = 20_000;
const YEAR_SPAN: i16 = 10;

pub(crate) type Latest = BTreeMap<String, (u16, u64)>;

#[derive(Deserialize)]
struct Meta {
	pages: u32,
}

#[derive(Deserialize)]
struct Record {
	countryiso3code: String,
	date: String,
	value: Option<Number>,
}

#[must_use]
pub fn indicator_url(indicator: &str, year: i16, page: u32) -> String {
	format!(
		"{indicator}?format=json&per_page={PAGE_SIZE}&date={}:{year}&page={page}",
		year.saturating_sub(YEAR_SPAN)
	)
}

pub(crate) fn latest_by_alpha_3(
	transport: &dyn Transport,
	indicator: &str,
	exponent: i8,
	year: i16,
) -> Result<Latest, Error> {
	let mut dated_list = Vec::new();
	let mut page: u32 = 1;
	loop {
		let body = transport.get(&indicator_url(indicator, year, page))?;
		let (meta, record_list): (Meta, Option<Vec<Record>>) =
			serde_json::from_slice(&body).map_err(Error::decode(INDICATOR_PAGE))?;
		dated_list.extend(
			record_list
				.unwrap_or_default()
				.iter()
				.filter_map(|record| dated(record, exponent)),
		);
		if page >= meta.pages {
			break;
		}
		page = page.saturating_add(1);
	}
	dated_list.sort_unstable();
	Ok(dated_list
		.into_iter()
		.map(|(alpha_3, found_year, value)| (alpha_3, (found_year, value)))
		.collect())
}

fn dated(record: &Record, exponent: i8) -> Option<(String, u16, u64)> {
	let year = record.date.parse().ok()?;
	let value = scaled(&record.value.as_ref()?.to_string(), exponent)?;
	Some((record.countryiso3code.clone(), year, value))
}
