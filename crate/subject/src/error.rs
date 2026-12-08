use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Item { id: String, message: String },
	Load(String),
	MissingFile(String),
	Parse { file: String, message: String },
	Store(store::Error),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Item { id, message } => write!(f, "{id}: {message}"),
			Self::Load(message) => write!(f, "{message}"),
			Self::MissingFile(path) => write!(f, "{path}: file is missing"),
			Self::Parse { file, message } => write!(f, "{file}: {message}"),
			Self::Store(source) => write!(f, "{source}"),
		}
	}
}

impl From<store::Error> for Error {
	fn from(error: store::Error) -> Self {
		Self::Store(error)
	}
}
