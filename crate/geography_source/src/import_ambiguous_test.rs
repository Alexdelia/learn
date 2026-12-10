use test_support::FakeTransport;

use crate::test_support::{ImportFixture, row};
use crate::wikidata_row::WikidataRow;

fn ambiguous_row(alpha_2: &str, alpha_3: &str, label: &str, field_list: &[&str]) -> WikidataRow {
	WikidataRow {
		ambiguous: field_list.iter().map(|&field| field.to_owned()).collect(),
		..row(alpha_2, alpha_3, label)
	}
}

#[test]
fn ambiguous_listed_and_written() {
	let fixture = ImportFixture::new();
	fixture.wikidata(vec![
		ambiguous_row("TR", "TUR", "T\u{fc}rkiye", &["phone", "area_tenth"]),
		ambiguous_row("FR", "FRA", "France", &["currency"]),
		row("DK", "DNK", "Denmark"),
	]);

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	let expected = [
		("france", "currency"),
		("turkiye", "area_tenth"),
		("turkiye", "phone"),
	];
	assert_eq!(
		report.ambiguous,
		expected
			.iter()
			.map(|&(id, field)| (id.to_owned(), field.to_owned()))
			.collect::<Vec<_>>()
	);
	assert_eq!(
		fixture.read("source/ambiguous.tsv"),
		"id\tfield\nfrance\tcurrency\nturkiye\tarea_tenth\nturkiye\tphone\n"
	);
}

#[test]
fn nothing_ambiguous_writes_header_only() {
	let fixture = ImportFixture::new();
	fixture
		.store()
		.write("source/ambiguous.tsv", b"id\tfield\nold\tphone\n")
		.unwrap();

	let report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(report.ambiguous, Vec::<(String, String)>::new());
	assert_eq!(fixture.read("source/ambiguous.tsv"), "id\tfield\n");
}
