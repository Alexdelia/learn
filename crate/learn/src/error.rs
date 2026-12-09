use core::fmt;
use std::io;

#[derive(Clone)]
pub(crate) enum Error {
	Anki(anki::Error),
	Command(String),
	LoginPrompt(String),
	Picture(picture::Error),
	Rank(rank::Error),
	Source(geography_source::Error),
	Store(store::Error),
	Subject(subject::Error),
	Sync(sync::Error),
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
			Self::Anki(source) => write!(f, "{source}"),
			Self::Command(message) | Self::Write(message) => f.write_str(&message),
			Self::LoginPrompt(message) => write!(f, "AnkiWeb login prompt: {message}"),
			Self::Picture(source) => write!(f, "{source}"),
			Self::Rank(source) => write!(f, "{source}"),
			Self::Source(source) => write!(f, "{source}"),
			Self::Store(source) => write!(f, "{source}"),
			Self::Subject(source) => write!(f, "{source}"),
			Self::Sync(source) => write!(f, "{source}"),
		}
	}
}

impl From<anki::Error> for Error {
	fn from(error: anki::Error) -> Self {
		Self::Anki(error)
	}
}

impl From<geography_source::Error> for Error {
	fn from(error: geography_source::Error) -> Self {
		Self::Source(error)
	}
}

impl From<io::Error> for Error {
	fn from(error: io::Error) -> Self {
		Self::Write(error.to_string())
	}
}

impl From<item::Error> for Error {
	fn from(error: item::Error) -> Self {
		if let item::Error::Store(source) = error {
			Self::Store(source)
		} else {
			Self::Command(error.to_string())
		}
	}
}

impl From<rank::Error> for Error {
	fn from(error: rank::Error) -> Self {
		Self::Rank(error)
	}
}

impl From<picture::Error> for Error {
	fn from(error: picture::Error) -> Self {
		Self::Picture(error)
	}
}

impl From<store::Error> for Error {
	fn from(error: store::Error) -> Self {
		Self::Store(error)
	}
}

impl From<subject::Error> for Error {
	fn from(error: subject::Error) -> Self {
		Self::Subject(error)
	}
}

impl From<sync::Error> for Error {
	fn from(error: sync::Error) -> Self {
		Self::Sync(error)
	}
}
