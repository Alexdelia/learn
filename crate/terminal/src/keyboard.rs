use core::cell::RefCell;
use core::fmt;
use std::io::{self, BufRead, ErrorKind, Write};

use rpassword::ConfigBuilder;

use crate::prompt::Prompt;

const TTY: &str = "/dev/tty";

pub struct Keyboard<'io> {
	input: RefCell<Box<dyn BufRead + 'io>>,
	output: RefCell<Box<dyn Write + 'io>>,
	tty: String,
}

impl Default for Keyboard<'static> {
	fn default() -> Self {
		Self::with(Box::new(io::stdin().lock()), Box::new(io::stdout()), TTY)
	}
}

impl<'io> Keyboard<'io> {
	fn show(&self, label: &str) -> io::Result<()> {
		let mut output = self.output.borrow_mut();
		output.write_all(label.as_bytes())?;
		output.flush()
	}

	#[must_use]
	pub fn with(input: Box<dyn BufRead + 'io>, output: Box<dyn Write + 'io>, tty: &str) -> Self {
		Self {
			input: RefCell::new(input),
			output: RefCell::new(output),
			tty: tty.to_owned(),
		}
	}
}

impl fmt::Debug for Keyboard<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Keyboard")
			.field("tty", &self.tty)
			.finish_non_exhaustive()
	}
}

impl Prompt for Keyboard<'_> {
	fn ask(&self, label: &str) -> io::Result<String> {
		self.show(label)?;
		let mut line = String::new();
		match self.input.borrow_mut().read_line(&mut line)? {
			0 => Err(ErrorKind::UnexpectedEof.into()),
			_ => Ok(line.trim().to_owned()),
		}
	}

	fn ask_secret(&self, label: &str) -> io::Result<String> {
		let config = ConfigBuilder::new()
			.input_file_path(self.tty.clone())
			.output_file_path(self.tty.clone())
			.build();
		rpassword::prompt_password_with_config(label, config)
			.map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", self.tty)))
	}
}
