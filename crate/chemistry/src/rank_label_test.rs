use item::Kind;
use jiff::civil::date;
use rank::{Period, RankFile, Ranked};

use crate::rank_label::rank_label;

fn ranked(id: &str, kind: Kind, rank: u16, views: u64) -> Ranked {
	Ranked {
		id: id.to_owned(),
		kind,
		rank,
		views,
	}
}

fn rank_file(ranked: Vec<Ranked>) -> RankFile {
	RankFile {
		period: Period {
			first: date(2025, 11, 1),
			last: date(2026, 10, 31),
		},
		ranked,
	}
}

fn element_file() -> RankFile {
	let mut list = vec![ranked("gold", Kind::Element, 1, 876_519)];
	list.extend((2..=118).map(|rank| ranked(&format!("e{rank}"), Kind::Element, rank, 1000)));
	rank_file(list)
}

#[test]
fn rank_field_html() {
	assert_eq!(
		rank_label(Some(&element_file()), "gold", Kind::Element),
		"<span class=\"least\">118</span><span class=\"of\">118</span><span class=\"views\">100%</span>"
	);
	assert_eq!(
		rank_label(Some(&element_file()), "e12", Kind::Element),
		"<span class=\"least\">107</span><span class=\"of\">118</span><span class=\"views\">0.1%</span>"
	);
}

#[test]
fn alloy_share_uses_top_alloy() {
	let file = rank_file(vec![
		ranked("gold", Kind::Element, 1, 876_519),
		ranked("bronze", Kind::Alloy, 1, 100_000),
		ranked("brass", Kind::Alloy, 2, 50_000),
	]);

	assert_eq!(
		rank_label(Some(&file), "brass", Kind::Alloy),
		"<span class=\"least\">1</span><span class=\"of\">2</span><span class=\"views\">50%</span>"
	);
}

#[test]
fn unranked_item_has_empty_rank() {
	assert_eq!(rank_label(Some(&element_file()), "iron", Kind::Element), "");
	assert_eq!(rank_label(None, "gold", Kind::Element), "");
}
