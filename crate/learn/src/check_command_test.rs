use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use test_support::FakeTransport;

use crate::command::run;
use crate::test_support::{ClosedWriter, Idle};

const GOOD: &str = "id = \"france\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"France\"\n\n[[capital]]\ncity = \"Paris\"\nrole = \"official\"\n\n[recognition.count]\nvalue = 193\nyear = 2024\nsource = \"https://s\"\n\n[[picture]]\nslot = 1\nkind = \"flag\"\nfile = \"picture-1.svg\"\nsource = \"https://s\"\nauthor = \"A\"\nlicense = \"CC0\"\n";
const MAP: &str = "\n[[picture]]\nslot = 2\nkind = \"map\"\nfile = \"picture-2.svg\"\nsource = \"https://s\"\nauthor = \"A\"\nlicense = \"CC0\"\n";

fn write_entry(root: &Path, id: &str, text: &str) {
	let dir = root.join("geography").join(id);
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("item.toml"), text).unwrap();
	fs::write(dir.join("picture-1.svg"), "x").unwrap();
	fs::write(dir.join("picture-2.svg"), "x").unwrap();
}

fn blank_name(text: &str) -> String {
	text.replace("official = \"France\"", "official = \"\"")
}

fn check_into(root: &Path, out: &mut dyn Write) -> Result<(), String> {
	let idle = Idle::new();
	let transport = FakeTransport::new();
	let argument_list: Vec<OsString> = ["learn", "check"].map(OsString::from).into();
	run(argument_list, &idle.world(root, &transport), out).map_err(|error| error.to_string())
}

fn check(root: &Path) -> (Result<(), String>, String) {
	let mut out = Vec::new();
	let result = check_into(root, &mut out);
	(result, String::from_utf8(out).unwrap())
}

#[test]
fn problem_exits_non_zero() {
	let directory = tempfile::tempdir().unwrap();
	write_entry(directory.path(), "france", &blank_name(GOOD));

	let (result, out) = check(directory.path());

	assert_eq!(result.unwrap_err(), "1 problem(s) found");
	assert!(out.starts_with("france: name.official"), "{out}");
}

#[test]
fn warning_only_exits_zero() {
	let directory = tempfile::tempdir().unwrap();
	write_entry(directory.path(), "france", &format!("{GOOD}{MAP}"));

	let (result, out) = check(directory.path());

	result.unwrap();
	assert_eq!(out, "france: warning: map has no framing\n");
}

#[test]
fn lists_every_bad_entry() {
	let directory = tempfile::tempdir().unwrap();
	write_entry(directory.path(), "france", &blank_name(GOOD));
	write_entry(directory.path(), "spain", "not toml [");

	let (result, out) = check(directory.path());

	assert_eq!(result.unwrap_err(), "2 problem(s) found");
	assert!(out.contains("france: "), "{out}");
	assert!(out.contains("spain: "), "{out}");
}

#[test]
fn clean_repo_is_silent() {
	let directory = tempfile::tempdir().unwrap();
	write_entry(directory.path(), "france", GOOD);

	let (result, out) = check(directory.path());

	result.unwrap();
	assert_eq!(out, "");
}

#[test]
fn write_failure_on_problem_is_an_error() {
	let directory = tempfile::tempdir().unwrap();
	write_entry(directory.path(), "france", &blank_name(GOOD));

	let error = check_into(directory.path(), &mut ClosedWriter).unwrap_err();

	assert_eq!(error, "closed");
}

#[test]
fn write_failure_on_warning_is_an_error() {
	let directory = tempfile::tempdir().unwrap();
	write_entry(directory.path(), "france", &format!("{GOOD}{MAP}"));

	let error = check_into(directory.path(), &mut ClosedWriter).unwrap_err();

	assert_eq!(error, "closed");
}

#[test]
fn unreadable_subject_dir_is_an_error() {
	let directory = tempfile::tempdir().unwrap();
	write_entry(directory.path(), "france", GOOD);
	let subject_dir = directory.path().join("geography");
	fs::set_permissions(&subject_dir, Permissions::from_mode(0o000)).unwrap();

	let (result, _) = check(directory.path());

	fs::set_permissions(&subject_dir, Permissions::from_mode(0o755)).unwrap();
	assert!(result.unwrap_err().contains("geography"));
}
