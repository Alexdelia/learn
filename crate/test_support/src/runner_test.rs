use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use process::{Output, Runner as _};

use crate::runner::FakeRunner;

fn output(stdout: &str) -> Output {
	Output {
		success: true,
		stdout: stdout.to_owned(),
		stderr: String::new(),
	}
}

#[test]
fn matched_call_returns_output_and_is_recorded() {
	let runner = FakeRunner::new();
	runner.respond("git status -s", output("clean"));

	let result = runner
		.run("git", &["status", "-s"], Path::new("."))
		.unwrap();

	assert_eq!(result.stdout, "clean");
	assert_eq!(runner.call_list(), ["git status -s"]);
}

#[test]
fn program_without_argument_is_bare() {
	let runner = FakeRunner::new();
	runner.respond("pwd", output("/"));

	assert!(runner.run("pwd", &[], Path::new(".")).unwrap().success);
}

#[test]
fn unmatched_call_is_error_and_recorded() {
	let runner = FakeRunner::new();

	let error = runner.run("git", &["log"], Path::new(".")).unwrap_err();

	assert_eq!(error.kind(), ErrorKind::NotFound);
	assert_eq!(runner.call_list(), ["git log"]);
}

#[test]
fn directory_is_recorded_per_call() {
	let runner = FakeRunner::new();
	runner.respond("pwd", output("/"));

	let _result = runner.run("pwd", &[], Path::new("/repo")).unwrap();
	let _missing = runner.run("ls", &[], Path::new("/other"));

	assert_eq!(
		runner.directory_list(),
		[PathBuf::from("/repo"), PathBuf::from("/other")]
	);
}
