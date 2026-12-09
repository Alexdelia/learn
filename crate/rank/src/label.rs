use core::fmt::Display;

use crate::rank_file::RankFile;
use crate::ranking::Ranked;
use crate::views_share::views_share;

#[must_use]
pub fn label<Kind>(file: Option<&RankFile>, id: &str, kind: Kind) -> String
where
	Kind: Display,
{
	let kind_text = kind.to_string();
	file.and_then(|ranks| {
		ranks
			.get(id)
			.map(|ranked| label_html(ranked, ranks.total(&kind_text), ranks.top_views(&kind_text)))
	})
	.unwrap_or_default()
}

fn label_html(ranked: &Ranked, total: u16, top: u64) -> String {
	let least = total.saturating_sub(ranked.rank).saturating_add(1);
	format!(
		"<span class=\"least\">{least}</span><span class=\"of\">{total}</span><span class=\"views\">{}</span>",
		views_share(ranked.views, top)
	)
}
