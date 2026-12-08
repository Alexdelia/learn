use std::path::{Path, PathBuf};

use chemistry::Chemistry;
use process::Output;
use subject::{Subject as _, SubjectName};
use test_support::{FakeRunner, FakeSubject};

use crate::error::Error;
use crate::gate::ensure_clean;

const STATUS: &str = "git status --porcelain --untracked-files=all -- chemistry anki";

fn output(success: bool, stdout: &str) -> Output {
	Output {
		success,
		stdout: stdout.to_owned(),
		stderr: "fatal: not a git repository".to_owned(),
	}
}

fn dirty(dir_list: &[&str], line_list: &[&str]) -> Error {
	Error::Dirty {
		dir_list: dir_list.iter().map(|dir| (*dir).to_owned()).collect(),
		line_list: line_list.iter().map(|line| (*line).to_owned()).collect(),
	}
}

#[test]
fn clean_tree_passes() {
	let runner = FakeRunner::new();
	runner.respond(STATUS, output(true, ""));

	assert_eq!(
		ensure_clean(&runner, Path::new("."), &[Chemistry.name()]),
		Ok(())
	);
	assert_eq!(runner.call_list(), [STATUS]);
}

#[test]
fn modified_file_refuses() {
	let runner = FakeRunner::new();
	runner.respond(STATUS, output(true, " M chemistry/iron/item.toml\n"));

	let error = ensure_clean(&runner, Path::new("."), &[Chemistry.name()]).unwrap_err();

	assert_eq!(
		error,
		dirty(&["chemistry", "anki"], &[" M chemistry/iron/item.toml"])
	);
	let message = error.to_string();
	assert!(message.contains("chemistry/iron/item.toml"));
	assert!(message.contains("commit"));
}

#[test]
fn untracked_file_refuses() {
	let runner = FakeRunner::new();
	runner.respond(
		STATUS,
		output(true, "?? chemistry/gold/\n M chemistry/iron/item.toml\n"),
	);

	let error = ensure_clean(&runner, Path::new("."), &[Chemistry.name()]).unwrap_err();

	assert_eq!(
		error,
		dirty(
			&["chemistry", "anki"],
			&["?? chemistry/gold/", " M chemistry/iron/item.toml"],
		)
	);
}

#[test]
fn git_failure_is_error() {
	let runner = FakeRunner::new();
	runner.respond(STATUS, output(false, ""));

	assert_eq!(
		ensure_clean(&runner, Path::new("."), &[Chemistry.name()]),
		Err(Error::Git("fatal: not a git repository".to_owned()))
	);
}

#[test]
fn git_failure_without_stderr_has_fixed_text() {
	let runner = FakeRunner::new();
	runner.respond(
		STATUS,
		Output {
			success: false,
			stdout: String::new(),
			stderr: " \n".to_owned(),
		},
	);

	assert_eq!(
		ensure_clean(&runner, Path::new("."), &[Chemistry.name()]),
		Err(Error::Git("git status failed".to_owned()))
	);
}

#[test]
fn git_runs_in_repo_root() {
	let runner = FakeRunner::new();
	runner.respond(STATUS, output(true, ""));

	ensure_clean(&runner, Path::new("/some/repo"), &[Chemistry.name()]).unwrap();

	assert_eq!(runner.directory_list(), [PathBuf::from("/some/repo")]);
}

#[test]
fn missing_git_is_error() {
	let runner = FakeRunner::new();

	let error = ensure_clean(&runner, Path::new("."), &[Chemistry.name()]).unwrap_err();

	assert_eq!(error, Error::Git(STATUS.to_owned()));
}

#[test]
fn gate_covers_anki_dir() {
	let runner = FakeRunner::new();
	runner.respond(STATUS, output(true, " M anki/collection/review.toml\n"));

	let error = ensure_clean(&runner, Path::new("."), &[Chemistry.name()]).unwrap_err();

	assert_eq!(
		error,
		dirty(&["chemistry", "anki"], &[" M anki/collection/review.toml"])
	);
}

#[test]
fn status_is_scoped_to_subject_dir() {
	let runner = FakeRunner::new();
	let status = "git status --porcelain --untracked-files=all -- geography anki";
	runner.respond(status, output(true, ""));
	let name = SubjectName {
		deck: "learn::geography",
		dir: "geography",
		model: "learn-geography",
	};

	assert_eq!(ensure_clean(&runner, Path::new("."), &[name]), Ok(()));
	assert_eq!(runner.call_list(), [status]);
}

#[test]
fn checks_every_subject_dir() {
	let runner = FakeRunner::new();
	let status = "git status --porcelain --untracked-files=all -- alpha beta anki";
	runner.respond(status, output(true, " M beta/two/item.toml\n"));
	let name_list = [FakeSubject::alpha().name(), FakeSubject::beta().name()];

	let error = ensure_clean(&runner, Path::new("."), &name_list).unwrap_err();

	assert_eq!(runner.call_list(), [status]);
	assert_eq!(
		error,
		dirty(&["alpha", "beta", "anki"], &[" M beta/two/item.toml"])
	);
}
