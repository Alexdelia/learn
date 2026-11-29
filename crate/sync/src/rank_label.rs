use item::Item;
use rank::{RankFile, label};

pub(crate) fn rank_label(file: Option<&RankFile>, item: &Item) -> String {
	file.and_then(|ranks| {
		ranks
			.get(&item.id)
			.map(|ranked| label(ranked.rank, ranks.total(item.kind)))
	})
	.unwrap_or_default()
}
