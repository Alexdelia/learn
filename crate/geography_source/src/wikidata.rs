extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use clock::Clock;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use transport::Transport;

use crate::entry_code::is_entry_code;
use crate::error::Error;
use crate::snapshot::Snapshot;
use crate::wikidata_field::{MissingAlpha3, wikidata_row};
use crate::wikidata_group::{Binding, Group, is_current, item_id};
use crate::wikidata_query::QUERY;
use crate::wikidata_row::WikidataRow;

pub const WIKIDATA: &str = "wikidata";
const ENDPOINT: &str = "https://query.wikidata.org/sparql";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WikidataSnapshot {
	pub dropped_list: Vec<String>,
	pub snapshot: Snapshot<WikidataRow>,
}

#[derive(Debug)]
pub(crate) struct ParsedWikidata {
	pub dropped_list: Vec<String>,
	pub row_list: Vec<WikidataRow>,
}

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
) -> Result<WikidataSnapshot, Error> {
	let body = transport.get(&wikidata_url())?;
	let parsed = parse_wikidata(&body)?;
	Ok(WikidataSnapshot {
		dropped_list: parsed.dropped_list,
		snapshot: Snapshot::new(ENDPOINT, clock, parsed.row_list),
	})
}

pub(crate) fn parse_wikidata(body: &[u8]) -> Result<ParsedWikidata, Error> {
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
	let mut parsed = ParsedWikidata {
		dropped_list: Vec::new(),
		row_list: Vec::new(),
	};
	for (qid, group) in &group_by_item {
		match wikidata_row(qid, group) {
			Ok(row) if is_entry_code(&row.alpha_2) => parsed.row_list.push(row),
			Err(MissingAlpha3 { alpha_2 }) if is_entry_code(&alpha_2) => {
				parsed.dropped_list.push(alpha_2);
			}
			Ok(_) | Err(_) => {}
		}
	}
	parsed
		.row_list
		.sort_by(|left, right| left.alpha_3.cmp(&right.alpha_3));
	parsed.dropped_list.sort_unstable();
	parsed.dropped_list.dedup();
	refuse_duplicate_alpha_3(&parsed.row_list)?;
	Ok(parsed)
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
