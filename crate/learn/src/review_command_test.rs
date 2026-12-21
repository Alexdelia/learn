use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use jiff::civil::date;
use jiff::tz::TimeZone;
use test_support::{
	FakeAccount, FakeClock, FakeCollection, FakeDesktopFile, FakePrompt, FakeRunner, FakeTransport,
};

use crate::command::run;
use crate::world::World;

struct ClosedWriter;

impl Write for ClosedWriter {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
		Err(io::Error::other("closed"))
	}
}

fn write_item(root: &Path, id: &str) {
	let text = format!(
		"id = \"{id}\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"Name of {id}\"\n"
	);
	fs::create_dir_all(root.join("geography").join(id)).unwrap();
	fs::write(root.join("geography").join(id).join("item.toml"), text).unwrap();
}

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 12, 9)
			.at(9, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn review(root: &Path, argument: &[&str]) -> Result<String, String> {
	let mut out = Vec::new();
	review_into(root, argument, &mut out).map(|()| String::from_utf8(out).unwrap())
}

fn review_into(root: &Path, argument: &[&str], out: &mut dyn Write) -> Result<(), String> {
	let account = FakeAccount::new();
	let clock = clock();
	let collection = FakeCollection::new();
	let desktop = FakeDesktopFile::new();
	let prompt = FakePrompt::new(&[], &[]);
	let runner = FakeRunner::new();
	let transport = FakeTransport::new();
	let world = World {
		account: &account,
		clock: &clock,
		collection: &collection,
		desktop: &desktop,
		prompt: &prompt,
		root: root.to_path_buf(),
		runner: &runner,
		source_transport: &transport,
		transport: &transport,
	};
	let argument_list: Vec<OsString> = ["learn", "review"]
		.iter()
		.chain(argument)
		.map(OsString::from)
		.collect();
	run(argument_list, &world, out).map_err(|error| error.to_string())
}

#[test]
fn writes_page_for_every_entry() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france");
	write_item(directory.path(), "spain");

	let out = review(directory.path(), &[]).unwrap();

	assert_eq!(out, "wrote .cache/geography-review.html\n");
	let html = fs::read_to_string(directory.path().join(".cache/geography-review.html")).unwrap();
	assert!(html.contains("<h2>france</h2>") && html.contains("<h2>spain</h2>"));
}

#[test]
fn writes_page_for_given_ids_only() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france");
	write_item(directory.path(), "spain");

	let out = review(directory.path(), &["spain"]).unwrap();

	assert_eq!(out, "wrote .cache/geography-review.html\n");
	let html = fs::read_to_string(directory.path().join(".cache/geography-review.html")).unwrap();
	assert!(!html.contains("<h2>france</h2>"));
}

#[test]
fn unknown_id_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france");

	let error = review(directory.path(), &["nowhere"]).unwrap_err();

	assert!(error.contains("nowhere"));
}

#[test]
fn unwritable_cache_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france");
	fs::write(directory.path().join(".cache"), b"").unwrap();

	let error = review(directory.path(), &[]).unwrap_err();

	assert!(error.contains(".cache"));
}

#[test]
fn closed_output_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france");

	ClosedWriter.flush().unwrap();

	let error = review_into(directory.path(), &[], &mut ClosedWriter).unwrap_err();

	assert!(error.contains("closed"));
}

#[test]
fn page_shows_map_without_framing_warning() {
	let directory = tempfile::tempdir().unwrap();
	let root = directory.path();
	fs::create_dir_all(root.join("geography/malta")).unwrap();
	fs::write(
		root.join("geography/malta/item.toml"),
		"id = \"malta\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"Malta\"\n\n[area]\nvalue = 316\nyear = 2024\n\n[[picture]]\nslot = 2\nkind = \"map\"\nfile = \"picture-2.png\"\n",
	)
	.unwrap();

	drop(review(root, &[]).unwrap());

	let html = fs::read_to_string(root.join(".cache/geography-review.html")).unwrap();
	assert!(html.contains("<li class=\"warning\">map has no framing</li>"));
}
