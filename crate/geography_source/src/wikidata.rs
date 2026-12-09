extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use clock::Clock;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use transport::Transport;

use crate::entry_code::is_entry_code;
use crate::error::Error;
use crate::snapshot::Snapshot;
use crate::wikidata_field::wikidata_row;
use crate::wikidata_group::{Binding, Group, is_current, item_id};
use crate::wikidata_query::QUERY;
use crate::wikidata_row::WikidataRow;

pub const WIKIDATA: &str = "wikidata";
const ENDPOINT: &str = "https://query.wikidata.org/sparql";

#[derive(Deserialize)]
struct Response {
	results: Results,
}

#[derive(Deserialize)]
struct Results {
	bindings: Vec<Binding>,
}

#[must_use]
pub fn wikidata_url() -> String {
	format!(
		"{ENDPOINT}?format=json&query={}",
		utf8_percent_encode(QUERY, NON_ALPHANUMERIC)
	)
}

pub fn wikidata_snapshot(
	transport: &dyn Transport,
	clock: &dyn Clock,
) -> Result<Snapshot<WikidataRow>, Error> {
	let body = transport.get(&wikidata_url())?;
	Ok(Snapshot::new(ENDPOINT, clock, parse_wikidata(&body)?))
}

pub(crate) fn parse_wikidata(body: &[u8]) -> Result<Vec<WikidataRow>, Error> {
	let response: Response = serde_json::from_slice(body).map_err(Error::decode(WIKIDATA))?;
	let mut group_by_item: BTreeMap<String, Group<'_>> = BTreeMap::new();
	for binding in response
		.results
		.bindings
		.iter()
		.filter(|found| is_current(found))
	{
		group_by_item
			.entry(item_id(binding))
			.or_default()
			.push(binding);
	}
	let mut row_list: Vec<WikidataRow> = group_by_item
		.iter()
		.filter_map(|(qid, group)| wikidata_row(qid, group))
		.filter(|row| is_entry_code(&row.alpha_2))
		.collect();
	row_list.sort_by(|left, right| left.alpha_3.cmp(&right.alpha_3));
	refuse_duplicate_alpha_3(&row_list)?;
	Ok(row_list)
}

fn refuse_duplicate_alpha_3(row_list: &[WikidataRow]) -> Result<(), Error> {
	let mut seen = BTreeSet::new();
	for row in row_list {
		if !seen.insert(row.alpha_3.as_str()) {
			return Err(Error::DuplicateAlpha3(row.alpha_3.clone()));
		}
	}
	Ok(())
}
