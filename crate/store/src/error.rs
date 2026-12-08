use core::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
	Decode { path: PathBuf },
	Io { message: String, path: PathBuf },
	NoItem(String),
}

impl Error {
	pub(crate) fn io(path: &Path, error: &io::Error) -> Self {
		Self::Io {
			message: error.to_string(),
			path: path.to_path_buf(),
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Decode { path } => write!(f, "{}: not valid UTF-8", path.display()),
			Self::Io { message, path } => write!(f, "{}: {message}", path.display()),
			Self::NoItem(id) => write!(f, "{id}: no such item"),
		}
	}
}
