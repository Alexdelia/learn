use test_support::FakeTransport;

use crate::test_support::{ImportFixture, flag_transport, row};
use crate::wikidata_row::WikidataRow;

const ENTRY: &str = "kind = \"country\"\n\n[name]\nofficial = \"Name\"\n";
const FLAG_SLOT: &str = "\n[[picture]]\nslot = 1\nkind = \"flag\"\nfile = \"picture-1.svg\"\nsource = \"s\"\nauthor = \"a\"\nlicense = \"l\"\n";

fn flag_row(alpha_2: &str, alpha_3: &str, label: &str) -> WikidataRow {
	WikidataRow {
		flag: Some("Flag.jpg".to_owned()),
		..row(alpha_2, alpha_3, label)
	}
}

#[test]
fn flag_fetched_only_for_created_entry() {
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("id = \"france\"\n{ENTRY}{FLAG_SLOT}"));
	fixture.wikidata(vec![
		flag_row("FR", "FRA", "France"),
		flag_row("DK", "DNK", "Denmark"),
	]);
	let transport = flag_transport("Flag.jpg");

	let report = fixture.run(&[], &transport).unwrap();

	assert_eq!(transport.request_list().len(), 2);
	assert!(
		fixture
			.text("denmark")
			.contains("slot = 1\nkind = \"flag\"\nfile = \"picture-1.jpg\"")
	);
	assert_eq!(fixture.read("denmark/picture-1.jpg"), "\u{7}");
	assert!(!fixture.text("france").contains("picture-1.jpg"));
	assert_eq!(report.flag_missing, Vec::<String>::new());
	assert_eq!(report.flag_failed, Vec::<(String, String)>::new());
}

#[test]
fn flag_not_refetched_for_existing_entry_without_slot_1() {
	let fixture = ImportFixture::new();
	fixture.item("bouvet_island", &format!("id = \"bouvet_island\"\n{ENTRY}"));
	fixture.wikidata(vec![flag_row("BV", "BVT", "Bouvet Island")]);
	let transport = flag_transport("Flag.jpg");

	let report = fixture.run(&[], &transport).unwrap();

	assert_eq!(transport.request_list().len(), 0);
	assert!(!fixture.text("bouvet_island").contains("[[picture]]"));
	assert_eq!(report.flag_missing, Vec::<String>::new());
	assert_eq!(report.flag_failed, Vec::<(String, String)>::new());
}

#[test]
fn row_without_flag_listed_missing() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![row("FR", "FRA", "France")]);
	let transport = FakeTransport::new();

	let report = fixture.run(&[], &transport).unwrap();

	assert_eq!(report.flag_missing, vec!["france"]);
	assert_eq!(transport.request_list().len(), 0);
}

#[test]
fn fetch_failure_listed_not_fatal() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![
		flag_row("FR", "FRA", "France"),
		flag_row("DK", "DNK", "Denmark"),
	]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(report.flag_missing, Vec::<String>::new());
	assert_eq!(report.flag_failed.len(), 2);
	assert_eq!(report.flag_failed[0].0, "denmark");
	assert!(report.flag_failed[0].1.contains("unreachable"));
	assert!(fixture.exists("france/item.toml"));
}

#[test]
fn failed_flag_counted_once() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![flag_row("FR", "FRA", "France")]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(report.flag_missing, Vec::<String>::new());
	assert_eq!(report.flag_failed.len(), 1);
	assert_eq!(report.flag_failed[0].0, "france");
}
