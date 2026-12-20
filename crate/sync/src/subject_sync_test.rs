use std::fs;
use std::path::Path;

use anki::Collection as _;
use jiff::civil::date;
use jiff::tz::TimeZone;
use process::Output;
use store::Store;
use test_support::{FakeClock, FakeCollection, FakeDesktopFile, FakeRunner, FakeSubject};

use crate::report::Report;
use crate::run::{World, run};

fn run_alpha(
	repo_root: &Path,
	setting_directory: &Path,
	collection: &FakeCollection,
	subject: &FakeSubject,
) -> Report {
	let runner = FakeRunner::new();
	runner.respond(
		"git status --porcelain --untracked-files=all -- alpha anki",
		Output {
			success: true,
			stdout: String::new(),
			stderr: String::new(),
		},
	);
	let clock = FakeClock::at(
		date(2026, 11, 29)
			.at(0, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	);
	let synced = run(&World {
		clock: &clock,
		collection,
		desktop: &FakeDesktopFile::new(),
		repo_root,
		runner: &runner,
		setting_store: &Store::new(setting_directory.to_path_buf()),
		subject_list: &[subject],
	})
	.unwrap();
	synced.outcome.unwrap();
	synced.report
}

#[test]
fn removed_item_is_not_offered_to_the_order_step() {
	let directory = tempfile::tempdir().unwrap();
	let setting_directory = tempfile::tempdir().unwrap();
	for id in ["one", "two"] {
		fs::create_dir_all(directory.path().join("alpha").join(id)).unwrap();
		fs::write(
			directory.path().join("alpha").join(id).join("item.toml"),
			"",
		)
		.unwrap();
	}
	let collection = FakeCollection::new();
	let first_subject = FakeSubject::alpha();
	let _first = run_alpha(
		directory.path(),
		setting_directory.path(),
		&collection,
		&first_subject,
	);
	let found = collection.find_notes("note:learn-alpha").unwrap();
	let two = collection
		.notes_info(&found)
		.unwrap()
		.into_iter()
		.find(|note| note.field["id"] == "two")
		.unwrap();
	collection.delete_note(two.note_id);
	let subject = FakeSubject::alpha();

	let report = run_alpha(
		directory.path(),
		setting_directory.path(),
		&collection,
		&subject,
	);

	assert_eq!(report.deleted_in_repo, ["two"]);
	assert_eq!(subject.order_view_id_list(), [["one"]]);
}
