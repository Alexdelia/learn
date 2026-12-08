use store::Store;

use crate::error::Error;
use crate::rank_file::{RankFile, parse};

pub(crate) const RANK_FILE: &str = "rank.tsv";

pub fn load(store: &Store) -> Result<Option<RankFile>, Error> {
	store
		.read_text(RANK_FILE)
		.map_err(Error::Store)?
		.map(|text| parse(&text))
		.transpose()
}
