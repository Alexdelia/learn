use core::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
	Io { message: String, path: PathBuf },
	Parse { message: String, what: String },
}

impl Error {
	pub(crate) fn io(path: &Path, error: &io::Error) -> Self {
		Self::Io {
			message: error.to_string(),
			path: path.to_path_buf(),
		}
	}

	pub(crate) fn parse(what: &str, message: &impl fmt::Display) -> Self {
		Self::Parse {
			message: message.to_string(),
			what: what.to_owned(),
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Io { message, path } => write!(f, "{}: {message}", path.display()),
			Self::Parse { message, what } => write!(f, "{what}: {message}"),
		}
	}
}
