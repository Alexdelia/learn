use geography::{Item, parse_item};
use test_support::FakeTransport;

use crate::test_support::ImportFixture;
use crate::test_support::row;
use crate::wikidata_row::WikidataRow;

fn sized_row(alpha_3: &str, population: Option<u64>, area_tenth: Option<u64>) -> WikidataRow {
	WikidataRow {
		area_tenth,
		area_year: area_tenth.map(|_| 2020),
		population,
		population_year: population.map(|_| 2024),
		..row(
			&alpha_3.chars().take(2).collect::<String>(),
			alpha_3,
			alpha_3,
		)
	}
}

fn parsed(fixture: &ImportFixture, id: &str) -> Item {
	parse_item(&fixture.text(id)).unwrap()
}

#[test]
fn rank_ties_share() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![
		sized_row("AAA", Some(100), Some(10)),
		sized_row("BBB", Some(90), Some(20)),
		sized_row("CCC", Some(90), Some(20)),
		sized_row("DDD", Some(80), None),
	]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let rank = |id: &str| {
		let rank = parsed(&fixture, id).world_rank;
		(rank.population, rank.area)
	};
	assert_eq!(rank("aaa"), (Some(1), Some(3)));
	assert_eq!(rank("bbb"), (Some(2), Some(1)));
	assert_eq!(rank("ccc"), (Some(2), Some(1)));
	assert_eq!(rank("ddd"), (Some(4), None));
}

#[test]
fn entry_without_figure_has_no_rank_table() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![sized_row("AAA", None, None)]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert!(!fixture.text("aaa").contains("world_rank"));
}

#[test]
fn movement_not_ranked() {
	let fixture = ImportFixture::new();
	fixture.item(
		"kurdistan",
		"id = \"kurdistan\"\nkind = \"movement\"\n\n[name]\nofficial = \"Kurdistan\"\n\n[population]\nvalue = 999999999\nyear = 2020\nsource = \"s\"\n\n[world_rank]\npopulation = 1\n",
	);
	fixture.wikidata(vec![sized_row("AAA", Some(100), None)]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let movement = parsed(&fixture, "kurdistan");
	assert_eq!(movement.world_rank.population, None);
	assert!(!fixture.text("kurdistan").contains("world_rank"));
	assert_eq!(parsed(&fixture, "aaa").world_rank.population, Some(1));
}

#[test]
fn territory_is_ranked_with_countries() {
	let fixture = ImportFixture::new();
	fixture.item(
		"greenland",
		"id = \"greenland\"\nkind = \"territory\"\ncontroller = \"denmark\"\n\n[name]\nofficial = \"Greenland\"\n\n[population]\nvalue = 150\nyear = 2020\nsource = \"s\"\n",
	);
	fixture.wikidata(vec![sized_row("AAA", Some(100), None)]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(parsed(&fixture, "greenland").world_rank.population, Some(1));
	assert_eq!(parsed(&fixture, "aaa").world_rank.population, Some(2));
}

#[test]
fn stale_rank_replaced_in_place() {
	let fixture = ImportFixture::new();
	fixture.item(
		"aaa",
		"id = \"aaa\"\nkind = \"country\"\n\n[name]\nofficial = \"AAA\"\n\n[world_rank]\npopulation = 7\narea = 9\n\n[population]\nvalue = 5\nyear = 2020\nsource = \"s\"\n",
	);
	fixture.wikidata(vec![sized_row("AAA", None, None)]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let text = fixture.text("aaa");
	assert!(text.contains("[world_rank]\npopulation = 1\n"));
	assert!(!text.contains("area = 9"));
}
