use core::cell::Cell;
use core::fmt;
use std::io::{self, BufRead as _, BufReader, ErrorKind, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::thread::{Builder, JoinHandle};

const STDERR_CHUNK_SIZE: u64 = 8 * 1024;
pub(crate) const STDERR_TAIL_SIZE: usize = 16 * 1024;

pub struct Pipe {
	argument_list: Vec<String>,
	directory: PathBuf,
	program: String,
	session: Cell<Option<Session>>,
}

struct Session {
	child: Child,
	stderr: JoinHandle<Vec<u8>>,
	stdin: ChildStdin,
	stdout: BufReader<ChildStdout>,
}

impl Pipe {
	pub fn exchange(&self, line: &str) -> io::Result<String> {
		if line.contains('\n') {
			return Err(io::Error::new(
				ErrorKind::InvalidInput,
				"line holds a newline",
			));
		}
		let mut session = match self.session.take() {
			Some(session) => session,
			None => self.spawn()?,
		};
		match session.send(line) {
			Some(reply) => {
				self.session.set(Some(session));
				Ok(reply)
			}
			None => Err(session.fail()),
		}
	}

	#[must_use]
	pub fn new(program: &str, argument_list: &[&str], directory: &Path) -> Self {
		Self {
			argument_list: argument_list
				.iter()
				.map(|&argument| argument.to_owned())
				.collect(),
			directory: directory.to_path_buf(),
			program: program.to_owned(),
			session: Cell::new(None),
		}
	}

	fn spawn(&self) -> io::Result<Session> {
		let mut child = Command::new(&self.program)
			.args(&self.argument_list)
			.current_dir(&self.directory)
			.stdin(Stdio::piped())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()?;
		let stdio = child
			.stdin
			.take()
			.zip(child.stdout.take())
			.zip(child.stderr.take());
		stdio.map_or(
			Err(ErrorKind::BrokenPipe.into()),
			|((stdin, stdout), stderr)| Session::start(child, stdin, stdout, stderr),
		)
	}
}

impl Drop for Pipe {
	fn drop(&mut self) {
		if let Some(session) = self.session.get_mut().take() {
			session.close();
		}
	}
}

impl fmt::Debug for Pipe {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Pipe")
			.field("program", &self.program)
			.field("argument_list", &self.argument_list)
			.field("directory", &self.directory)
			.finish_non_exhaustive()
	}
}

impl Session {
	fn close(mut self) {
		drop(self.stdin);
		drop(self.stdout);
		drop(self.child.wait());
		drop(self.stderr.join());
	}

	fn fail(mut self) -> io::Error {
		drop(self.child.kill());
		let status = self
			.child
			.wait()
			.map_or(String::new(), |status| format!(" ({status})"));
		let tail = self.stderr.join().unwrap_or_default();
		let text = String::from_utf8_lossy(&tail);
		let message = text.trim();
		io::Error::other(if message.is_empty() {
			format!("exited{status}")
		} else {
			message.to_owned()
		})
	}

	fn send(&mut self, line: &str) -> Option<String> {
		let mut reply = Vec::new();
		let delivered = self
			.stdin
			.write_all(format!("{line}\n").as_bytes())
			.and_then(|()| self.stdout.read_until(b'\n', &mut reply))
			.is_ok();
		String::from_utf8_lossy(&reply)
			.strip_suffix('\n')
			.filter(|_| delivered)
			.map(str::to_owned)
	}

	fn start(
		child: Child,
		stdin: ChildStdin,
		stdout: ChildStdout,
		stderr: ChildStderr,
	) -> io::Result<Self> {
		Builder::new()
			.spawn(move || keep_tail(stderr))
			.map(|stderr_reader| Self {
				child,
				stderr: stderr_reader,
				stdin,
				stdout: BufReader::new(stdout),
			})
	}
}

fn keep_tail(stderr: ChildStderr) -> Vec<u8> {
	let mut reader = BufReader::new(stderr);
	let mut tail = Vec::new();
	while (&mut reader)
		.take(STDERR_CHUNK_SIZE)
		.read_until(b'\n', &mut tail)
		.is_ok_and(|size| size > 0)
	{
		let excess = tail.len().saturating_sub(STDERR_TAIL_SIZE);
		drop(tail.drain(..excess));
	}
	tail
}
