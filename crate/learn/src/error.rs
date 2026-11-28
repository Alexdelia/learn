use core::fmt;
use std::io;

#[derive(Clone)]
pub(crate) enum Error {
	Command(String),
	Rank(rank::Error),
	Write(String),
}

impl fmt::Debug for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(&self.to_string())
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Command(message) | Self::Write(message) => f.write_str(&message),
			Self::Rank(source) => write!(f, "{source}"),
		}
	}
}

impl From<io::Error> for Error {
	fn from(error: io::Error) -> Self {
		Self::Write(error.to_string())
	}
}

impl From<rank::Error> for Error {
	fn from(error: rank::Error) -> Self {
		Self::Rank(error)
	}
}
