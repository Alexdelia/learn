use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use jiff::civil::date;
use jiff::tz::TimeZone;
use test_support::{FakeClock, FakeTransport};

use crate::command::run;
use crate::world::World;

const THUMB: &str = "https://upload.wikimedia.org/thumb/Bromine_vial.jpg/800px-Bromine_vial.jpg";

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	iron\telement\tIron\tFe\t26\tIron\n\
	gold\telement\tGold\tAu\t79\tGold\n\
	bronze\talloy\tBronze\t\t\tBronze\n";

struct ClosedWriter;

impl Write for ClosedWriter {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
		Err(io::Error::other("closed"))
	}
}

fn argument_list(text: &[&str]) -> Vec<OsString> {
	text.iter().map(OsString::from).collect()
}

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 11, 28)
			.at(0, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn repo() -> tempfile::TempDir {
	let directory = tempfile::tempdir().unwrap();
	let chemistry = directory.path().join("chemistry");
	fs::create_dir_all(&chemistry).unwrap();
	fs::write(chemistry.join("index.tsv"), INDEX).unwrap();
	directory
}

fn world<'world>(
	directory: &tempfile::TempDir,
	transport: &'world FakeTransport,
	clock: &'world FakeClock,
) -> World<'world> {
	World {
		transport,
		clock,
		root: directory.path().to_path_buf(),
	}
}

fn fake_with_views() -> FakeTransport {
	let fake = FakeTransport::new();
	let period = rank::last_twelve_months(date(2026, 11, 28));
	for (title, views) in [("Iron", 5_u64), ("Gold", 10_u64), ("Bronze", 7_u64)] {
		fake.respond(
			&rank::pageview_url(title, &period),
			Ok(format!(r#"{{"items":[{{"views":{views}}}]}}"#).into_bytes()),
		);
	}
	fake
}

#[test]
fn rank_command_prints_summary() {
	let directory = repo();
	let fake = fake_with_views();
	let clock = clock();
	let world = world(&directory, &fake, &clock);
	let mut out = Vec::new();

	run(argument_list(&["learn", "rank"]), &world, &mut out).unwrap();

	assert_eq!(
		String::from_utf8(out).unwrap(),
		"ranked 2 elements, 1 alloys over 2025-11-01..2026-10-31\n"
	);
	assert!(directory.path().join("chemistry/rank.tsv").is_file());
}

#[test]
fn unknown_command_is_error() {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let world = world(&directory, &fake, &clock);

	let result = run(argument_list(&["learn", "fly"]), &world, &mut Vec::new());

	assert!(result.unwrap_err().to_string().contains("fly"));
}

#[test]
fn help_lists_commands() {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let world = world(&directory, &fake, &clock);
	let mut out = Vec::new();

	run(argument_list(&["learn", "--help"]), &world, &mut out).unwrap();

	assert!(String::from_utf8(out).unwrap().contains("rank"));
}

#[test]
fn rank_failure_is_error() {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let world = world(&directory, &fake, &clock);

	let result = run(argument_list(&["learn", "rank"]), &world, &mut Vec::new());

	assert!(result.unwrap_err().to_string().starts_with("iron: "));
}

#[test]
fn write_failure_is_error() {
	let directory = repo();
	let fake = fake_with_views();
	let clock = clock();
	let world = world(&directory, &fake, &clock);

	let result = run(argument_list(&["learn", "rank"]), &world, &mut ClosedWriter);

	assert_eq!(result.unwrap_err().to_string(), "closed");
}

#[test]
fn closed_writer_flushes() {
	ClosedWriter.flush().unwrap();
}

fn fake_with_image() -> FakeTransport {
	let fake = FakeTransport::new();
	fake.respond(
		&picture::info_url("File:Bromine_vial.jpg"),
		Ok(format!(
			r#"{{"query":{{"pages":[{{"imageinfo":[{{"thumburl":"{THUMB}","descriptionurl":"https://d","extmetadata":{{"Artist":{{"value":"Jane"}},"LicenseShortName":{{"value":"CC0"}}}}}}]}}]}}}}"#
		)
		.into_bytes()),
	);
	fake.respond(THUMB, Ok(vec![7]));
	fake
}

fn add_iron(directory: &tempfile::TempDir) -> PathBuf {
	let item_dir = directory.path().join("chemistry/iron");
	fs::create_dir_all(&item_dir).unwrap();
	fs::write(
		item_dir.join("item.toml"),
		"id = \"iron\"\nkind = \"element\"\nname = \"Iron\"\n",
	)
	.unwrap();
	item_dir
}

fn image_arguments() -> Vec<OsString> {
	argument_list(&["learn", "image", "iron", "File:Bromine_vial.jpg"])
}

#[test]
fn image_command_saves() {
	let directory = repo();
	let item_dir = add_iron(&directory);
	let fake = fake_with_image();
	let clock = clock();
	let world = world(&directory, &fake, &clock);
	let mut out = Vec::new();

	run(image_arguments(), &world, &mut out).unwrap();

	assert_eq!(
		String::from_utf8(out).unwrap(),
		"saved iron/image.jpg by Jane\n"
	);
	assert_eq!(fs::read(item_dir.join("image.jpg")).unwrap(), vec![7]);
	let text = fs::read_to_string(item_dir.join("item.toml")).unwrap();
	assert!(text.contains("author = \"Jane\""));
}

#[test]
fn image_fetch_failure_is_error() {
	let directory = repo();
	let fake = FakeTransport::new();
	let clock = clock();
	let world = world(&directory, &fake, &clock);

	let result = run(image_arguments(), &world, &mut Vec::new());

	assert!(result.unwrap_err().to_string().contains("unreachable"));
}

#[test]
fn image_for_missing_item_is_error() {
	let directory = repo();
	let fake = fake_with_image();
	let clock = clock();
	let world = world(&directory, &fake, &clock);

	let result = run(image_arguments(), &world, &mut Vec::new());

	assert_eq!(result.unwrap_err().to_string(), "iron: no such item");
}

#[test]
fn image_write_failure_is_error() {
	let directory = repo();
	let _item_dir = add_iron(&directory);
	let fake = fake_with_image();
	let clock = clock();
	let world = world(&directory, &fake, &clock);

	let result = run(image_arguments(), &world, &mut ClosedWriter);

	assert_eq!(result.unwrap_err().to_string(), "closed");
}
