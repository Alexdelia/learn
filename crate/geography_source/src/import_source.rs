use store::Store;

use crate::error::Error;
use crate::pew::PEW;
use crate::pew_row::PewRow;
use crate::snapshot::{read_snapshot, snapshot_path};
use crate::wikidata::WIKIDATA;
use crate::wikidata_row::WikidataRow;
use crate::world_bank::WORLD_BANK;
use crate::world_bank_row::WorldBankRow;

pub(crate) struct Source {
	pub fetched_year: u16,
	pub pew_list: Vec<PewRow>,
	pub row_list: Vec<WikidataRow>,
	pub world_bank_list: Vec<WorldBankRow>,
}

pub(crate) struct RowSource<'source> {
	pub fetched_year: u16,
	pub pew_list: Vec<&'source PewRow>,
	pub row: &'source WikidataRow,
	pub world_bank_row: Option<&'source WorldBankRow>,
}

impl Source {
	pub(crate) fn row_source<'source>(
		&'source self,
		row: &'source WikidataRow,
	) -> RowSource<'source> {
		RowSource {
			fetched_year: self.fetched_year,
			pew_list: self
				.pew_list
				.iter()
				.filter(|pew| pew.alpha_3 == row.alpha_3)
				.collect(),
			row,
			world_bank_row: self
				.world_bank_list
				.iter()
				.find(|bank| bank.alpha_3 == row.alpha_3),
		}
	}
}

pub(crate) fn read_source(store: &Store) -> Result<Source, Error> {
	let wikidata = read_snapshot::<WikidataRow>(store, WIKIDATA)?;
	let fetched_year = wikidata
		.fetched
		.split('-')
		.next()
		.and_then(|year| year.parse().ok())
		.ok_or_else(|| Error::Decode {
			what: snapshot_path(WIKIDATA),
			message: format!("bad fetch date {}", wikidata.fetched),
		})?;
	Ok(Source {
		fetched_year,
		pew_list: read_snapshot(store, PEW)?.row_list,
		row_list: wikidata.row_list,
		world_bank_list: read_snapshot(store, WORLD_BANK)?.row_list,
	})
}
