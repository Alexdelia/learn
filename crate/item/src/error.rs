use core::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
	Parse { message: String, what: String },
	Store(store::Error),
}

impl Error {
	pub(crate) fn parse(what: &str, message: &impl fmt::Display) -> Self {
		Self::Parse {
			message: message.to_string(),
			what: what.to_owned(),
		}
	}
}

impl From<store::Error> for Error {
	fn from(error: store::Error) -> Self {
		Self::Store(error)
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Parse { message, what } => write!(f, "{what}: {message}"),
			Self::Store(source) => write!(f, "{source}"),
		}
	}
}
