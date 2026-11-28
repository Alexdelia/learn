use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Anki(anki::Error),
	FieldMismatch {
		expected: Vec<String>,
		found: Vec<String>,
	},
	Item {
		id: String,
		message: String,
	},
	MissingFile(String),
	Store(item::Error),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Anki(source) => write!(f, "{source}"),
			Self::FieldMismatch { expected, found } => write!(
				f,
				"note type fields differ: expected [{}], found [{}]",
				expected.join(", "),
				found.join(", ")
			),
			Self::Item { id, message } => write!(f, "{id}: {message}"),
			Self::MissingFile(path) => write!(f, "{path}: file is missing"),
			Self::Store(source) => write!(f, "{source}"),
		}
	}
}

impl From<anki::Error> for Error {
	fn from(error: anki::Error) -> Self {
		Self::Anki(error)
	}
}

impl From<item::Error> for Error {
	fn from(error: item::Error) -> Self {
		Self::Store(error)
	}
}
