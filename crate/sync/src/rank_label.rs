use item::{Item, Store};
use rank::{RankFile, label, parse};

use crate::error::Error;

const RANK_FILE: &str = "rank.tsv";

pub(crate) fn load_rank(store: &Store) -> Result<Option<RankFile>, Error> {
	Ok(store
		.read(RANK_FILE)?
		.map(|bytes| parse(&String::from_utf8_lossy(&bytes)))
		.transpose()?)
}

pub(crate) fn rank_label(file: Option<&RankFile>, item: &Item) -> String {
	file.and_then(|ranks| {
		ranks
			.get(&item.id)
			.map(|ranked| label(ranked.rank, ranks.total(item.kind)))
	})
	.unwrap_or_default()
}
