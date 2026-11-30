use std::fs;
use std::io::{self, BufReader, ErrorKind, Read, Write};

use crate::keyboard::Keyboard;
use crate::prompt::Prompt as _;

struct ClosedWriter;

impl Write for ClosedWriter {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
		Err(io::Error::other("closed"))
	}
}

struct BrokenReader;

impl Read for BrokenReader {
	fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
		Err(io::Error::other("broken"))
	}
}

#[test]
fn ask_writes_label_and_returns_trimmed_line() {
	let mut written = Vec::new();
	let keyboard = Keyboard::with(
		Box::new(b"  user \nnext\n".as_slice()),
		Box::new(&mut written),
		"/no/tty",
	);

	assert_eq!(keyboard.ask("name: ").unwrap(), "user");
	drop(keyboard);
	assert_eq!(written, b"name: ");
}

#[test]
fn ask_at_end_of_input_fails() {
	let keyboard = Keyboard::with(Box::new(b"".as_slice()), Box::new(Vec::new()), "/no/tty");

	assert_eq!(
		keyboard.ask("name: ").unwrap_err().kind(),
		ErrorKind::UnexpectedEof
	);
}

#[test]
fn ask_reports_write_failure() {
	let keyboard = Keyboard::with(
		Box::new(b"user\n".as_slice()),
		Box::new(ClosedWriter),
		"/no/tty",
	);

	assert_eq!(keyboard.ask("name: ").unwrap_err().to_string(), "closed");
}

#[test]
fn ask_reports_read_failure() {
	let keyboard = Keyboard::with(
		Box::new(BufReader::new(BrokenReader)),
		Box::new(Vec::new()),
		"/no/tty",
	);

	assert_eq!(keyboard.ask("name: ").unwrap_err().to_string(), "broken");
}

#[test]
fn ask_secret_without_tty_fails() {
	let directory = tempfile::tempdir().unwrap();
	let missing = directory.path().join("tty");
	let keyboard = Keyboard::with(
		Box::new(b"".as_slice()),
		Box::new(Vec::new()),
		missing.to_str().unwrap(),
	);

	let error = keyboard.ask_secret("password: ").unwrap_err();

	assert_eq!(error.kind(), ErrorKind::NotFound);
	let message = error.to_string();
	assert!(
		message.starts_with(&format!("{}: ", missing.display())),
		"{message}"
	);
	assert!(message.contains("os error"), "{message}");
}

#[test]
fn ask_secret_reads_tty_line() {
	let directory = tempfile::tempdir().unwrap();
	let tty = directory.path().join("tty");
	fs::write(&tty, " secret \n").unwrap();
	let keyboard = Keyboard::with(
		Box::new(b"".as_slice()),
		Box::new(Vec::new()),
		tty.to_str().unwrap(),
	);

	assert_eq!(keyboard.ask_secret("").unwrap(), " secret ");
}

#[test]
fn default_keyboard_debug_names_type() {
	assert_eq!(
		format!("{:?}", Keyboard::default()),
		r#"Keyboard { tty: "/dev/tty", .. }"#
	);
}

#[test]
fn closed_writer_flushes() {
	ClosedWriter.flush().unwrap();
}
