use std::fs;

use jiff::civil::date;
use jiff::tz::TimeZone;
use serde::ser::Error as _;
use serde::{Deserialize, Serialize, Serializer};
use store::Store;
use test_support::FakeClock;

use crate::error::Error;
use crate::snapshot::{Snapshot, read_snapshot, snapshot_path, write_snapshot};

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Row {
	alpha_3: String,
}

struct Unwritable;

impl Serialize for Unwritable {
	fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		Err(S::Error::custom("refused"))
	}
}

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 12, 9)
			.at(13, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn snapshot() -> Snapshot<Row> {
	Snapshot::new(
		"https://example.org/",
		&clock(),
		vec![Row {
			alpha_3: "FRA".to_owned(),
		}],
	)
}

#[test]
fn new_takes_fetch_date_from_clock() {
	assert_eq!(snapshot().fetched, "2026-12-09");
	assert_eq!(snapshot().source, "https://example.org/");
}

#[test]
fn round_trip() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	write_snapshot(&store, "wikidata", &snapshot()).unwrap();

	assert_eq!(
		read_snapshot::<Row>(&store, "wikidata").unwrap(),
		snapshot()
	);
}

#[test]
fn written_under_source_dir_with_trailing_newline() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	write_snapshot(&store, "pew", &snapshot()).unwrap();

	let text = fs::read_to_string(directory.path().join("source/pew.json")).unwrap();
	assert!(text.starts_with("{\n  \"fetched\": \"2026-12-09\",\n"));
	assert!(text.ends_with("}\n"));
	assert_eq!(snapshot_path("pew"), "source/pew.json");
}

#[test]
fn written_text_is_ascii_and_reads_back() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let snapshot = Snapshot::new(
		"https://example.org/",
		&clock(),
		vec![Row {
			alpha_3: "\u{20ac}".to_owned(),
		}],
	);

	write_snapshot(&store, "wikidata", &snapshot).unwrap();

	let text = fs::read_to_string(directory.path().join("source/wikidata.json")).unwrap();
	assert!(text.is_ascii());
	assert!(text.contains("\\u20ac"));
	assert_eq!(read_snapshot::<Row>(&store, "wikidata").unwrap(), snapshot);
}

#[test]
fn missing_snapshot_is_store_error() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	let error = read_snapshot::<Row>(&store, "wikidata").unwrap_err();

	assert!(matches!(error, Error::Store(_)));
}

#[test]
fn malformed_snapshot_is_decode_error() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	store.write("source/wikidata.json", b"{").unwrap();

	let error = read_snapshot::<Row>(&store, "wikidata").unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("source/wikidata.json: bad body: ")
	);
}

#[test]
fn unwritable_row_is_encode_error() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let unwritable = Snapshot::new("https://example.org/", &clock(), vec![Unwritable]);

	let error = write_snapshot(&store, "pew", &unwritable).unwrap_err();

	assert_eq!(
		error,
		Error::Encode {
			what: "source/pew.json".to_owned(),
			message: "refused".to_owned(),
		}
	);
}

#[test]
fn unwritable_store_is_store_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::write(directory.path().join("source"), b"").unwrap();
	let store = Store::new(directory.path().to_path_buf());

	let error = write_snapshot(&store, "pew", &snapshot()).unwrap_err();

	assert!(matches!(error, Error::Store(_)));
}
