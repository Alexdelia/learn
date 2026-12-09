use item::Kind;
use jiff::civil::date;

use crate::label::label;
use crate::period::Period;
use crate::rank_file::RankFile;
use crate::ranking::Ranked;

fn ranked(id: &str, kind: &str, rank: u16, views: u64) -> Ranked {
	Ranked {
		id: id.to_owned(),
		kind: kind.to_owned(),
		rank,
		views,
	}
}

fn rank_file() -> RankFile {
	RankFile {
		period: Period {
			first: date(2025, 11, 1),
			last: date(2026, 10, 31),
		},
		ranked: vec![
			ranked("france", "country", 1, 1000),
			ranked("denmark", "country", 2, 250),
			ranked("morocco", "country", 3, 100),
			ranked("greenland", "territory", 1, 400),
		],
	}
}

#[test]
fn label_counts_least_famous_within_kind() {
	assert_eq!(
		label(Some(&rank_file()), "france", "country"),
		"<span class=\"least\">3</span><span class=\"of\">3</span><span class=\"views\">100%</span>"
	);
	assert_eq!(
		label(Some(&rank_file()), "denmark", "country"),
		"<span class=\"least\">2</span><span class=\"of\">3</span><span class=\"views\">25%</span>"
	);
	assert_eq!(
		label(Some(&rank_file()), "greenland", "territory"),
		"<span class=\"least\">1</span><span class=\"of\">1</span><span class=\"views\">100%</span>"
	);
}

#[test]
fn unranked_id_or_missing_file_is_empty() {
	assert_eq!(label(Some(&rank_file()), "kurdistan", "movement"), "");
	assert_eq!(label(None, "france", "country"), "");
}

fn chemistry_ranked(id: &str, kind: Kind, rank: u16, views: u64) -> Ranked {
	ranked(id, &kind.to_string(), rank, views)
}

fn chemistry_file(ranked: Vec<Ranked>) -> RankFile {
	RankFile {
		period: Period {
			first: date(2025, 11, 1),
			last: date(2026, 10, 31),
		},
		ranked,
	}
}

fn element_file() -> RankFile {
	let mut list = vec![chemistry_ranked("gold", Kind::Element, 1, 876_519)];
	list.extend(
		(2..=118).map(|rank| chemistry_ranked(&format!("e{rank}"), Kind::Element, rank, 1000)),
	);
	chemistry_file(list)
}

#[test]
fn chemistry_kind_label_html() {
	assert_eq!(
		label(Some(&element_file()), "gold", Kind::Element),
		"<span class=\"least\">118</span><span class=\"of\">118</span><span class=\"views\">100%</span>"
	);
	assert_eq!(
		label(Some(&element_file()), "e12", Kind::Element),
		"<span class=\"least\">107</span><span class=\"of\">118</span><span class=\"views\">0.1%</span>"
	);
}

#[test]
fn alloy_share_uses_top_alloy() {
	let file = chemistry_file(vec![
		chemistry_ranked("gold", Kind::Element, 1, 876_519),
		chemistry_ranked("bronze", Kind::Alloy, 1, 100_000),
		chemistry_ranked("brass", Kind::Alloy, 2, 50_000),
	]);

	assert_eq!(
		label(Some(&file), "brass", Kind::Alloy),
		"<span class=\"least\">1</span><span class=\"of\">2</span><span class=\"views\">50%</span>"
	);
}

#[test]
fn unranked_chemistry_item_has_empty_label() {
	assert_eq!(label(Some(&element_file()), "iron", Kind::Element), "");
	assert_eq!(label(None, "gold", Kind::Element), "");
}
