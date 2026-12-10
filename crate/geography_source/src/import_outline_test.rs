use outline::{Feature, outline_svg};
use test_support::FakeTransport;

use crate::natural_earth::NATURAL_EARTH_URL;
use crate::test_support::{ImportFixture, row, square_feature};

const WEST_SQUARE: [(f64, f64); 5] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
const EAST_SQUARE: [(f64, f64); 5] = [(5.0, 0.0), (6.0, 0.0), (6.0, 1.0), (5.0, 1.0), (5.0, 0.0)];
const LONG_SLIVER: [(f64, f64); 5] = [
	(0.0, 0.0),
	(100.0, 0.0),
	(100.0, 1.0),
	(0.0, 1.0),
	(0.0, 0.0),
];
const FRANCE: &str = "id = \"france\"\nkind = \"country\"\n\n[name]\nofficial = \"France\"\n";

fn feature(alpha_3: &str, polygon: &[(f64, f64)]) -> Feature {
	Feature {
		alpha_3: alpha_3.to_owned(),
		name: alpha_3.to_owned(),
		polygon_list: vec![polygon.to_vec()],
	}
}

#[test]
fn outline_written_by_alpha_3() {
	let fixture = ImportFixture::new();
	fixture.item("france", FRANCE);
	fixture.wikidata(vec![row("FR", "FRA", "France")]);

	let report = fixture
		.run(
			&[square_feature("DEU"), square_feature("FRA")],
			&FakeTransport::new(),
		)
		.unwrap();

	assert_eq!(
		fixture.read("france/outline.svg"),
		outline_svg(&square_feature("FRA")).unwrap()
	);
	assert!(fixture.text("france").contains(&format!(
		"[outline]\nfile = \"outline.svg\"\nsource = \"{NATURAL_EARTH_URL}\"\n"
	)));
	assert_eq!(report.outline_missing, Vec::<String>::new());
}

#[test]
fn outline_merges_map_units() {
	let fixture = ImportFixture::new();
	fixture.item("france", FRANCE);
	fixture.wikidata(vec![row("FR", "FRA", "France")]);
	let mut merged = feature("FRA", &WEST_SQUARE);
	merged.polygon_list.push(EAST_SQUARE.to_vec());

	let _report = fixture
		.run(
			&[feature("FRA", &WEST_SQUARE), feature("FRA", &EAST_SQUARE)],
			&FakeTransport::new(),
		)
		.unwrap();

	assert_eq!(
		fixture.read("france/outline.svg"),
		outline_svg(&merged).unwrap()
	);
}

#[test]
fn renamed_map_unit_codes_match_entries() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![
		row("PS", "PSE", "Palestine"),
		row("XK", "XKS", "Kosovo"),
	]);

	let report = fixture
		.run(
			&[square_feature("PSX"), square_feature("KOS")],
			&FakeTransport::new(),
		)
		.unwrap();

	assert_eq!(report.outline_missing, Vec::<String>::new());
	assert!(fixture.exists("palestine/outline.svg"));
	assert!(fixture.exists("kosovo/outline.svg"));
}

#[test]
fn antarctica_map_unit_skipped() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![row("AQ", "ATA", "Antarctica")]);

	let report = fixture
		.run(&[square_feature("ATA")], &FakeTransport::new())
		.unwrap();

	assert_eq!(report.outline_missing, vec!["antarctica"]);
}

#[test]
fn outline_missing_listed() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![
		row("FR", "FRA", "France"),
		row("KI", "KIR", "Kiribati"),
	]);
	let sliver = feature("KIR", &LONG_SLIVER);

	let report = fixture.run(&[sliver], &FakeTransport::new()).unwrap();

	assert_eq!(report.outline_missing, vec!["france", "kiribati"]);
	assert!(!fixture.exists("kiribati/outline.svg"));
	assert!(!fixture.text("kiribati").contains("[outline]"));
}

#[test]
fn existing_outline_kept_when_not_drawn() {
	let fixture = ImportFixture::new();
	let text = format!("{FRANCE}\n[outline]\nfile = \"hand.svg\"\nsource = \"hand\"\n");
	fixture.item("france", &text);
	fixture.wikidata(vec![row("FR", "FRA", "France")]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert!(fixture.text("france").contains("file = \"hand.svg\""));
	assert_eq!(report.outline_missing, Vec::<String>::new());
}

#[test]
fn entry_code_alpha_3_wins_over_row() {
	let fixture = ImportFixture::new();
	fixture.item(
		"france",
		&format!("{FRANCE}\n[code]\nalpha_2 = \"FR\"\nalpha_3 = \"FXX\"\nsource = \"hand\"\n"),
	);
	fixture.wikidata(vec![row("FR", "FRA", "France")]);

	let report = fixture
		.run(&[square_feature("FXX")], &FakeTransport::new())
		.unwrap();

	assert_eq!(report.outline_missing, Vec::<String>::new());
}

#[test]
fn stale_outline_rewritten_in_place() {
	let fixture = ImportFixture::new();
	fixture.item(
		"france",
		&format!("{FRANCE}\n[outline]\nfile = \"old.svg\"\nsource = \"old\"\n\n[[capital]]\ncity = \"Paris\"\nrole = \"official\"\n"),
	);
	fixture.wikidata(vec![row("FR", "FRA", "France")]);

	let _report = fixture
		.run(&[square_feature("FRA")], &FakeTransport::new())
		.unwrap();

	let text = fixture.text("france");
	assert!(text.contains(&format!(
		"[outline]\nfile = \"outline.svg\"\nsource = \"{NATURAL_EARTH_URL}\"\n\n[[capital]]"
	)));
}

#[test]
fn row_less_entry_drawn_through_id_map() {
	let fixture = ImportFixture::new();
	fixture.item(
		"somaliland",
		"id = \"somaliland\"\nkind = \"country\"\n\n[name]\nofficial = \"Somaliland\"\n",
	);
	fixture.item(
		"kurdistan",
		"id = \"kurdistan\"\nkind = \"movement\"\n\n[name]\nofficial = \"Kurdistan\"\n",
	);

	let report = fixture
		.run(
			&[square_feature("SOL"), square_feature("CYN")],
			&FakeTransport::new(),
		)
		.unwrap();

	assert_eq!(
		fixture.read("somaliland/outline.svg"),
		outline_svg(&square_feature("SOL")).unwrap()
	);
	assert!(
		fixture
			.text("somaliland")
			.contains("[outline]\nfile = \"outline.svg\"")
	);
	assert!(!fixture.exists("kurdistan/outline.svg"));
	assert_eq!(report.outline_missing, Vec::<String>::new());
}
