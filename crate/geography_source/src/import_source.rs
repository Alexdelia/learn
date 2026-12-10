use store::Store;

use crate::alpha_3_alias::world_bank_alpha_3;
use crate::error::Error;
use crate::pew::PEW;
use crate::pew_row::PewRow;
use crate::snapshot::{Snapshot, read_snapshot};
use crate::wikidata::WIKIDATA;
use crate::wikidata_row::WikidataRow;
use crate::world_bank::WORLD_BANK;
use crate::world_bank_row::WorldBankRow;

pub(crate) struct Source {
	pub pew: Snapshot<PewRow>,
	pub wikidata: Snapshot<WikidataRow>,
	pub world_bank: Snapshot<WorldBankRow>,
}

pub(crate) struct RowSource<'source> {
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
			pew_list: self
				.pew
				.row_list
				.iter()
				.filter(|pew| pew.alpha_3 == row.alpha_3)
				.collect(),
			row,
			world_bank_row: self
				.world_bank
				.row_list
				.iter()
				.find(|bank| bank.alpha_3 == world_bank_alpha_3(&row.alpha_3)),
		}
	}
}

pub(crate) fn read_source(store: &Store) -> Result<Source, Error> {
	let wikidata = read_snapshot(store, WIKIDATA)?;
	Ok(Source {
		pew: read_snapshot(store, PEW)?,
		wikidata,
		world_bank: read_snapshot(store, WORLD_BANK)?,
	})
}
