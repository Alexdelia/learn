use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::pipe::{Pipe, STDERR_TAIL_SIZE};

const FLOOD: &str = r#"i=0; while [ "$i" -lt 2000 ]; do echo xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx; i=$((i + 1)); done"#;

fn shell(script: &str, directory: &Path) -> Pipe {
	Pipe::new("sh", &["-c", script], directory)
}

#[test]
fn new_spawns_nothing() {
	let directory = tempfile::tempdir().unwrap();

	drop(shell(": > spawned; cat", directory.path()));

	assert!(!directory.path().join("spawned").exists());
}

#[test]
fn exchange_round_trips_through_cat() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = Pipe::new("cat", &[], directory.path());

	let reply = pipe.exchange(r#"{"action": "version"}"#).unwrap();

	assert_eq!(reply, r#"{"action": "version"}"#);
}

#[test]
fn exchange_reuses_one_child() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell("echo x >> count; cat", directory.path());

	assert_eq!(pipe.exchange("first").unwrap(), "first");
	assert_eq!(pipe.exchange("second").unwrap(), "second");

	let count = fs::read_to_string(directory.path().join("count")).unwrap();
	assert_eq!(count.lines().count(), 1);
}

#[test]
fn exchange_reports_missing_program() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = Pipe::new("no-such-program-x", &[], directory.path());

	let error = pipe.exchange("line").unwrap_err();

	assert_eq!(error.kind(), ErrorKind::NotFound);
}

#[test]
fn exchange_reports_stderr_when_child_exits() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell("echo boom >&2", directory.path());

	let error = pipe.exchange("line").unwrap_err();

	assert_eq!(error.to_string(), "boom");
}

#[test]
fn exchange_reports_exited_when_stderr_empty() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell("read -r line", directory.path());

	let error = pipe.exchange("line").unwrap_err();

	assert_eq!(error.to_string(), "exited (exit status: 0)");
}

#[test]
fn exchange_reports_signal_when_child_killed() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell("kill -9 $$", directory.path());

	let error = pipe.exchange("line").unwrap_err();

	assert_eq!(error.to_string(), "exited (signal: 9 (SIGKILL))");
}

#[test]
fn exchange_refuses_line_with_newline() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell(": > spawned; cat", directory.path());

	let error = pipe.exchange("first\nsecond").unwrap_err();

	assert_eq!(error.kind(), ErrorKind::InvalidInput);
	assert!(!directory.path().join("spawned").exists());
}

#[test]
fn exchange_reports_stderr_when_child_closed_stdin() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell(
		r#"read -r line; exec 0<&-; echo boom >&2; echo "$line""#,
		directory.path(),
	);
	assert_eq!(pipe.exchange("first").unwrap(), "first");

	let error = pipe.exchange("second").unwrap_err();

	assert_eq!(error.to_string(), "boom");
}

#[test]
fn exchange_reports_stderr_when_reply_is_cut() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell("printf half; echo boom >&2", directory.path());

	let error = pipe.exchange("line").unwrap_err();

	assert_eq!(error.to_string(), "boom");
}

#[test]
fn exchange_respawns_after_child_exits() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell(
		r#"echo x >> count; read -r line; echo "$line""#,
		directory.path(),
	);
	assert_eq!(pipe.exchange("first").unwrap(), "first");
	assert_eq!(
		pipe.exchange("second").unwrap_err().to_string(),
		"exited (exit status: 0)"
	);

	assert_eq!(pipe.exchange("third").unwrap(), "third");

	let count = fs::read_to_string(directory.path().join("count")).unwrap();
	assert_eq!(count.lines().count(), 2);
}

#[test]
fn exchange_survives_stderr_flood() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell(&format!("{{ {FLOOD}; }} >&2; cat"), directory.path());

	let reply = pipe.exchange("line").unwrap();

	assert_eq!(reply, "line");
}

#[test]
fn exchange_keeps_stderr_tail() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell(
		&format!("{{ {FLOOD}; }} >&2; echo last words >&2"),
		directory.path(),
	);

	let message = pipe.exchange("line").unwrap_err().to_string();

	assert!(message.ends_with("x\nlast words"));
	assert!(message.len() <= STDERR_TAIL_SIZE);
}

#[test]
fn drop_waits_for_child() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell(
		r#"read -r line; echo "$line"; cat > /dev/null; i=0; while [ "$i" -lt 2000 ]; do i=$((i + 1)); done; : > done"#,
		directory.path(),
	);
	assert_eq!(pipe.exchange("line").unwrap(), "line");

	drop(pipe);

	assert!(directory.path().join("done").exists());
}

#[test]
fn debug_names_program() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = Pipe::new("cat", &[], directory.path());

	assert!(format!("{pipe:?}").contains("cat"));
}

#[test]
fn drop_returns_when_child_floods_stdout() {
	let directory = tempfile::tempdir().unwrap();
	let pipe = shell(
		&format!(r#"read -r line; echo "$line"; cat > /dev/null; {FLOOD}"#),
		directory.path(),
	);
	assert_eq!(pipe.exchange("line").unwrap(), "line");

	drop(pipe);
}
