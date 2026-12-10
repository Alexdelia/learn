use crate::pew_row::PewRow;
use crate::religion_group::ReligionGroup;
use crate::wikidata_row::WikidataRow;
use crate::world_bank_row::WorldBankRow;

pub(crate) fn row(alpha_2: &str, alpha_3: &str, label: &str) -> WikidataRow {
	WikidataRow {
		alpha_2: alpha_2.to_owned(),
		alpha_3: alpha_3.to_owned(),
		label: Some(label.to_owned()),
		qid: format!("Q{alpha_3}"),
		..WikidataRow::default()
	}
}

pub(crate) fn world_bank_row(alpha_3: &str) -> WorldBankRow {
	WorldBankRow {
		alpha_3: alpha_3.to_owned(),
		area_tenth: None,
		area_year: None,
		population: None,
		population_year: None,
	}
}

pub(crate) fn pew_row(alpha_3: &str, group: ReligionGroup, share: u16, year: u16) -> PewRow {
	PewRow {
		alpha_3: alpha_3.to_owned(),
		group,
		share,
		year,
	}
}
