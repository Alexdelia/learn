use jiff::civil::date;

use crate::period::Period;
use crate::rank_file::{RankFile, parse, render};
use crate::ranking::Ranked;

const CHEMISTRY_FILE: &str = include_str!("../../../chemistry/rank.tsv");

const HEADER: &str = "id\tkind\tviews\trank\tfirst\tlast\n";

fn period() -> Period {
	Period {
		first: date(2025, 11, 1),
		last: date(2026, 10, 31),
	}
}

fn file() -> RankFile {
	RankFile {
		period: period(),
		ranked: vec![
			Ranked {
				id: "iron".to_owned(),
				kind: "element".to_owned(),
				rank: 12,
				views: 1_234_567,
			},
			Ranked {
				id: "bronze".to_owned(),
				kind: "alloy".to_owned(),
				rank: 3,
				views: 456_789,
			},
		],
	}
}

#[test]
fn render_then_parse_round_trips() {
	let text = render(&file()).unwrap();

	assert_eq!(
		text,
		format!(
			"{HEADER}iron\telement\t1234567\t12\t2025-11-01\t2026-10-31\nbronze\talloy\t456789\t3\t2025-11-01\t2026-10-31\n"
		)
	);
	assert_eq!(parse(&text).unwrap(), file());
}

#[test]
fn get_finds_id() {
	assert_eq!(file().get("bronze").map(|ranked| ranked.rank), Some(3));
	assert_eq!(file().get("gold"), None);
}

#[test]
fn total_counts_kind() {
	assert_eq!(file().total("element"), 1);
	assert_eq!(file().total("alloy"), 1);
}

#[test]
fn top_views_per_kind() {
	let mut ranked = file();
	ranked.ranked.push(Ranked {
		id: "gold".to_owned(),
		kind: "element".to_owned(),
		rank: 1,
		views: 2_000_000,
	});

	assert_eq!(ranked.top_views("element"), 2_000_000);
	assert_eq!(ranked.top_views("alloy"), 456_789);
	assert_eq!(
		RankFile {
			ranked: Vec::new(),
			..file()
		}
		.top_views("alloy"),
		0
	);
}

#[test]
fn rows_with_different_periods_are_error() {
	let text = format!(
		"{HEADER}iron\telement\t1\t1\t2025-11-01\t2026-10-31\nbronze\talloy\t1\t1\t2025-10-01\t2026-09-30\n"
	);

	let error = parse(&text).unwrap_err();

	assert!(error.to_string().contains("line 3: period differs"));
}

#[test]
fn header_only_is_error() {
	assert!(parse(HEADER).unwrap_err().to_string().contains("no row"));
}

#[test]
fn wrong_header_is_error() {
	assert!(
		parse("id\n")
			.unwrap_err()
			.to_string()
			.contains("wrong header")
	);
}

#[test]
fn bad_cell_is_error() {
	for (row, name) in [
		("iron\telement\tmany\t1\t2025-11-01\t2026-10-31", "views"),
		("iron\telement\t1\tfirst\t2025-11-01\t2026-10-31", "rank"),
		("iron\telement\t1\t1\tsoon\t2026-10-31", "first"),
		("iron\telement\t1\t1\t2025-11-01\tlate", "last"),
	] {
		let error = parse(&format!("{HEADER}{row}\n")).unwrap_err();

		assert!(
			error.to_string().contains(&format!("line 2: {name}: ")),
			"{error}"
		);
	}
}

#[test]
fn render_rejects_tab_in_id() {
	let mut bad = file();
	bad.ranked[0].id = "ir\ton".to_owned();

	assert!(render(&bad).unwrap_err().to_string().contains("column 1"));
}

#[test]
fn chemistry_file_round_trips_byte_identical() {
	assert_eq!(
		render(&parse(CHEMISTRY_FILE).unwrap()).unwrap(),
		CHEMISTRY_FILE
	);
}
