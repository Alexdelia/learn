use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Anki(anki::Error),
	DuplicateNote {
		count: usize,
		id: String,
	},
	FieldMismatch {
		expected: Vec<String>,
		found: Vec<String>,
	},
	Item {
		id: String,
		message: String,
	},
	MissingFile(String),
	Parse {
		file: String,
		message: String,
	},
	Rank(rank::Error),
	Store(item::Error),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Anki(source) => write!(f, "{source}"),
			Self::DuplicateNote { count, id } => {
				write!(f, "{count} Anki notes have id {id}: delete one in Anki")
			}
			Self::FieldMismatch { expected, found } => write!(
				f,
				"note type fields differ: expected [{}], found [{}]",
				expected.join(", "),
				found.join(", ")
			),
			Self::Item { id, message } => write!(f, "{id}: {message}"),
			Self::MissingFile(path) => write!(f, "{path}: file is missing"),
			Self::Parse { file, message } => write!(f, "{file}: {message}"),
			Self::Rank(source) => write!(f, "{source}"),
			Self::Store(source) => write!(f, "{source}"),
		}
	}
}

impl From<anki::Error> for Error {
	fn from(error: anki::Error) -> Self {
		Self::Anki(error)
	}
}

impl From<rank::Error> for Error {
	fn from(error: rank::Error) -> Self {
		Self::Rank(error)
	}
}

impl From<item::Error> for Error {
	fn from(error: item::Error) -> Self {
		Self::Store(error)
	}
}
