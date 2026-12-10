use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use geography::parse_item;
use test_support::FakeTransport;

use crate::error::Error;
use crate::test_support::{
	ImportFixture, broken_png_transport, flag_transport, row, square_feature,
};
use crate::wikidata_row::{Driving, WikidataRow};

const ENTRY: &str = "id = \"france\"\nkind = \"country\"\n\n[name]\nofficial = \"France\"\n";

fn france_row() -> WikidataRow {
	row("FR", "FRA", "France")
}

fn assert_entry_error(error: &Error, message: &str) {
	assert_eq!(error.to_string(), format!("france: {message}"));
}

#[test]
fn area_field_of_wrong_type_is_error() {
	let fixture = ImportFixture::new();
	fixture.item("france", &format!("area = 5\n{ENTRY}"));
	fixture.wikidata(vec![WikidataRow {
		area_tenth: Some(1),
		..france_row()
	}]);

	let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

	assert_entry_error(&error, "area: not a table");
}

#[test]
fn unwritable_outline_is_error() {
	let fixture = ImportFixture::new();
	fixture.item("france", ENTRY);
	fixture.block_with_directory("france/outline.svg");
	fixture.wikidata(vec![france_row()]);

	let error = fixture
		.run(&[square_feature("FRA")], &FakeTransport::new())
		.unwrap_err();

	assert!(error.to_string().contains("outline.svg"));
}

#[test]
fn unwritable_entry_is_error() {
	let fixture = ImportFixture::new();
	fixture.block_with_file("france");
	fixture.wikidata(vec![france_row()]);

	let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

	assert!(error.to_string().contains("france"));
}

#[test]
fn unwritable_ambiguous_list_is_error() {
	let fixture = ImportFixture::new();
	fixture.block_with_directory("source/ambiguous.tsv");

	let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

	assert!(error.to_string().contains("ambiguous.tsv"));
}

#[test]
fn missing_snapshot_is_error_naming_it() {
	for name in ["wikidata", "world_bank", "pew"] {
		let fixture = ImportFixture::new();
		fixture
			.store()
			.remove(&format!("source/{name}.json"))
			.unwrap();

		let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

		assert!(error.to_string().contains(name), "{error}");
	}
}

#[test]
fn undecodable_flag_listed_not_fatal() {
	let fixture = ImportFixture::new();
	fixture.item("france", ENTRY);
	fixture.wikidata(vec![WikidataRow {
		flag: Some("Flag.png".to_owned()),
		..france_row()
	}]);

	let report = fixture.run(&[], &broken_png_transport("Flag.png")).unwrap();

	assert_eq!(report.flag_missing, vec!["france"]);
	assert_eq!(report.flag_failed.len(), 1);
}

#[test]
fn unwritable_flag_picture_listed_not_fatal() {
	let fixture = ImportFixture::new();
	fixture.item("france", ENTRY);
	fixture.block_with_directory("france/picture-1.jpg");
	fixture.wikidata(vec![WikidataRow {
		flag: Some("Flag.jpg".to_owned()),
		..france_row()
	}]);

	let report = fixture.run(&[], &flag_transport("Flag.jpg")).unwrap();

	assert_eq!(report.flag_missing, vec!["france"]);
	assert_eq!(
		parse_item(&fixture.text("france"))
			.unwrap()
			.picture_list
			.len(),
		0
	);
}

#[test]
fn driving_left_seeded() {
	let fixture = ImportFixture::new();
	fixture.item("france", ENTRY);
	fixture.wikidata(vec![WikidataRow {
		driving: Some(Driving::Left),
		..france_row()
	}]);

	let _report = fixture.run(&[], &FakeTransport::new()).unwrap();

	assert_eq!(
		parse_item(&fixture.text("france"))
			.unwrap()
			.driving
			.unwrap()
			.to_string(),
		"left"
	);
}

#[test]
fn unlistable_store_is_error() {
	let fixture = ImportFixture::new();
	fs::set_permissions(fixture.path(), Permissions::from_mode(0o311)).unwrap();

	let result = fixture.run(&[], &FakeTransport::new());

	fs::set_permissions(fixture.path(), Permissions::from_mode(0o755)).unwrap();
	let _error = result.unwrap_err();
}

#[test]
fn undecodable_item_is_error() {
	let fixture = ImportFixture::new();
	fixture
		.store()
		.write("france/item.toml", &[0xff, 0xfe])
		.unwrap();

	let error = fixture.run(&[], &FakeTransport::new()).unwrap_err();

	assert!(error.to_string().contains("france"));
}
