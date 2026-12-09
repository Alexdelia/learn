use std::fs;
use std::io::Write;
use std::path::Path;

use jiff::civil::date;
use test_support::FakeTransport;

use crate::error::Error;
use crate::rank_command::rank_command;
use crate::test_support::{ClosedWriter, Idle, RefusingWriter};

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	iron\telement\tIron\tFe\t26\tIron\n\
	gold\telement\tGold\tAu\t79\tGold\n\
	bronze\talloy\tBronze\t\t\tBronze\n";
const PERIOD: &str = "2025-12-01..2026-11-30";

fn repo(item_list: Vec<(String, String)>) -> tempfile::TempDir {
	let directory = tempfile::tempdir().unwrap();
	let chemistry = directory.path().join("chemistry");
	fs::create_dir_all(&chemistry).unwrap();
	fs::write(chemistry.join("index.tsv"), INDEX).unwrap();
	for (id, text) in item_list {
		let item_dir = directory.path().join("geography").join(&id);
		fs::create_dir_all(&item_dir).unwrap();
		fs::write(item_dir.join("item.toml"), text).unwrap();
	}
	directory
}

fn geography_item(id: &str, kind: &str, wikipedia: Option<&str>) -> String {
	let title = wikipedia.map_or_default(|found| format!("wikipedia = \"{found}\"\n"));
	format!("id = \"{id}\"\nkind = \"{kind}\"\n{title}\n[name]\nofficial = \"{id}\"\n")
}

fn titled(id: &str, kind: &str, wikipedia: &str) -> (String, String) {
	(id.to_owned(), geography_item(id, kind, Some(wikipedia)))
}

fn untitled(id: &str, kind: &str) -> (String, String) {
	(id.to_owned(), geography_item(id, kind, None))
}

fn respond_views(idle: &Idle) {
	let period = rank::last_twelve_months(date(2026, 12, 9));
	for (title, views) in [
		("Iron", 5_u64),
		("Gold", 10_u64),
		("Bronze", 7_u64),
		("France", 20_u64),
		("Greenland", 3_u64),
	] {
		idle.user_transport().respond(
			&rank::pageview_url(title, &period),
			Ok(format!(r#"{{"items":[{{"views":{views}}}]}}"#).into_bytes()),
		);
	}
}

fn rank_into(root: &Path, out: &mut dyn Write) -> Result<(), Error> {
	let idle = Idle::new();
	respond_views(&idle);
	rank_command(&idle.world(root, &FakeTransport::new()), out)
}

fn rank(root: &Path) -> Result<String, Error> {
	let mut out = Vec::new();
	rank_into(root, &mut out)?;
	Ok(String::from_utf8_lossy(&out).into_owned())
}

#[test]
fn rank_covers_both_subjects() {
	let directory = repo(vec![
		titled("france", "country", "France"),
		titled("greenland", "territory", "Greenland"),
	]);

	let out = rank(directory.path()).unwrap();

	assert_eq!(
		out,
		format!(
			"ranked 2 elements, 1 alloys over {PERIOD}\n\
			ranked 1 countries, 1 territories, 0 movements over {PERIOD}\n"
		)
	);
	assert!(directory.path().join("chemistry/rank.tsv").is_file());
	let geography_rank = fs::read_to_string(directory.path().join("geography/rank.tsv")).unwrap();
	assert!(geography_rank.contains("france\tcountry\t20\t1\t"));
	assert!(geography_rank.contains("greenland\tterritory\t3\t1\t"));
}

#[test]
fn no_titled_geography_entry_skips_its_refresh() {
	let directory = repo(Vec::new());

	let out = rank(directory.path()).unwrap();

	assert_eq!(
		out,
		format!(
			"ranked 2 elements, 1 alloys over {PERIOD}\n\
			no geography entry has a wikipedia title\n"
		)
	);
	assert!(directory.path().join("chemistry/rank.tsv").is_file());
	assert!(!directory.path().join("geography/rank.tsv").exists());
}

#[test]
fn entry_without_wikipedia_skipped_and_listed() {
	let directory = repo(vec![
		titled("france", "country", "France"),
		untitled("morocco", "country"),
		untitled("western_sahara", "territory"),
	]);

	let out = rank(directory.path()).unwrap();

	assert!(out.ends_with(&format!(
		"ranked 1 countries, 0 territories, 0 movements over {PERIOD}\n\
		not ranked, no wikipedia title: morocco, western_sahara\n"
	)));
	let geography_rank = fs::read_to_string(directory.path().join("geography/rank.tsv")).unwrap();
	assert!(!geography_rank.contains("morocco"));
}

#[test]
fn bad_geography_item_fails_before_chemistry_is_ranked() {
	let directory = repo(vec![("france".to_owned(), "id = [".to_owned())]);

	let error = rank(directory.path()).unwrap_err();

	assert!(error.to_string().starts_with("france: "));
	assert!(!directory.path().join("chemistry/rank.tsv").exists());
}

#[test]
fn geography_fetch_failure_is_error() {
	let directory = repo(vec![titled("chad", "country", "Chad")]);

	let error = rank(directory.path()).unwrap_err();

	assert!(error.to_string().starts_with("chad: "));
}

#[test]
fn chemistry_fetch_failure_is_error() {
	let directory = repo(Vec::new());
	let idle = Idle::new();

	let error = rank_command(
		&idle.world(directory.path(), &FakeTransport::new()),
		&mut Vec::new(),
	)
	.unwrap_err();

	assert!(error.to_string().starts_with("iron: "));
}

#[test]
fn rank_without_index_is_error() {
	let directory = repo(Vec::new());
	fs::remove_file(directory.path().join("chemistry/index.tsv")).unwrap();

	let error = rank(directory.path()).unwrap_err();

	assert!(
		error
			.to_string()
			.ends_with("chemistry/index.tsv: No such file or directory (os error 2)")
	);
}

#[test]
fn write_failure_is_error() {
	let directory = repo(Vec::new());

	let error = rank_into(directory.path(), &mut ClosedWriter).unwrap_err();

	assert_eq!(error.to_string(), "closed");
}

#[test]
fn geography_summary_write_failure_is_error() {
	let directory = repo(vec![titled("france", "country", "France")]);

	let error = rank_into(
		directory.path(),
		&mut RefusingWriter {
			refused: "countries",
		},
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn refusing_writer_flushes_and_accepts_other_text() {
	let mut writer = RefusingWriter { refused: "x" };

	writer.flush().unwrap();
	assert_eq!(writer.write(b"ok").unwrap(), 2);
}
