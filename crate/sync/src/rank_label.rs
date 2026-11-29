use item::Kind;
use rank::{RankFile, Ranked};

use crate::views_share::views_share;

pub(crate) fn rank_label(file: Option<&RankFile>, id: &str, kind: Kind) -> String {
	file.and_then(|ranks| {
		ranks
			.get(id)
			.map(|ranked| rank_html(ranked, ranks.total(kind), ranks.top_views(kind)))
	})
	.unwrap_or_default()
}

fn rank_html(ranked: &Ranked, total: u16, top: u64) -> String {
	let least = total.saturating_sub(ranked.rank).saturating_add(1);
	format!(
		"<span class=\"least\">{least}</span><span class=\"of\">{total}</span><span class=\"views\">{}</span>",
		views_share(ranked.views, top)
	)
}
