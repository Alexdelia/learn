use core::fmt;

use crate::writable::{NOT_BARE, NULL_INSIDE};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	BadKey(String),
	Conflict(String),
	NullInside(String),
	Parse { message: String, path: String },
	Store(store::Error),
}

impl Error {
	pub(crate) fn parse(path: &str, message: &impl fmt::Display) -> Self {
		Self::Parse {
			message: message.to_string(),
			path: path.to_owned(),
		}
	}
}

impl From<store::Error> for Error {
	fn from(source: store::Error) -> Self {
		Self::Store(source)
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::BadKey(key) => write!(f, "{key}: {NOT_BARE}"),
			Self::Conflict(path) => write!(f, "resolve the conflict in {path}"),
			Self::NullInside(key) => write!(f, "{key}: {NULL_INSIDE}"),
			Self::Parse { message, path } => write!(f, "{path}: {message}"),
			Self::Store(source) => write!(f, "{source}"),
		}
	}
}
