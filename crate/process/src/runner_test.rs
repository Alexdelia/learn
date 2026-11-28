use std::io::ErrorKind;

use crate::runner::{Runner as _, SystemRunner};

#[test]
fn runs_in_directory() {
	let directory = tempfile::tempdir().unwrap();
	let expected = directory.path().canonicalize().unwrap();

	let output = SystemRunner.run("pwd", &[], &expected).unwrap();

	assert!(output.success);
	assert_eq!(output.stdout.trim(), expected.to_str().unwrap());
}

#[test]
fn failure_is_reported() {
	let directory = tempfile::tempdir().unwrap();

	let output = SystemRunner.run("false", &[], directory.path()).unwrap();

	assert!(!output.success);
}

#[test]
fn stderr_is_captured() {
	let directory = tempfile::tempdir().unwrap();

	let output = SystemRunner
		.run("ls", &["no-such-file-x"], directory.path())
		.unwrap();

	assert_ne!(output.stderr, "");
}

#[test]
fn missing_program_is_error() {
	let directory = tempfile::tempdir().unwrap();

	let error = SystemRunner
		.run("no-such-program-x", &[], directory.path())
		.unwrap_err();

	assert_eq!(error.kind(), ErrorKind::NotFound);
}
