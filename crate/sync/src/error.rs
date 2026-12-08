use core::fmt;

const MISMATCH_HINT: &str = "; see learn sync --help, \"Note type changed\"";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Anki(anki::Error),
	Dirty(Vec<String>),
	DuplicateNote {
		count: usize,
		id: String,
	},
	FieldMismatch {
		expected: Vec<String>,
		found: Vec<String>,
	},
	Git(String),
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
	Setting(setting::Error),
	Store(store::Error),
	TemplateMismatch {
		expected: Vec<String>,
		found: Vec<String>,
	},
	UnsyncedEdit {
		file: String,
		key: String,
	},
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Anki(source) => write!(f, "{source}"),
			Self::Dirty(line_list) => write!(
				f,
				"chemistry/ or anki/ has uncommitted changes, commit it first:\n{}",
				line_list.join("\n")
			),
			Self::DuplicateNote { count, id } => {
				write!(f, "{count} Anki notes have id {id}: delete one in Anki")
			}
			Self::FieldMismatch { expected, found } => write!(
				f,
				"note type fields differ: expected [{}], found [{}]{MISMATCH_HINT}",
				expected.join(", "),
				found.join(", ")
			),
			Self::Git(message) => write!(f, "git: {message}"),
			Self::Item { id, message } => write!(f, "{id}: {message}"),
			Self::MissingFile(path) => write!(f, "{path}: file is missing"),
			Self::Parse { file, message } => write!(f, "{file}: {message}"),
			Self::Rank(source) => write!(f, "{source}"),
			Self::Setting(source) => write!(f, "{source}"),
			Self::Store(source) => write!(f, "{source}"),
			Self::TemplateMismatch { expected, found } => write!(
				f,
				"note type card templates differ: expected [{}], found [{}]{MISMATCH_HINT}",
				expected.join(", "),
				found.join(", ")
			),
			Self::UnsyncedEdit { file, key } => write!(
				f,
				"{file}: {key} changed since the last sync: run learn sync first"
			),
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

impl From<setting::Error> for Error {
	fn from(error: setting::Error) -> Self {
		Self::Setting(error)
	}
}

impl From<item::Error> for Error {
	fn from(error: item::Error) -> Self {
		match error {
			item::Error::Parse { message, what } => Self::Parse {
				file: what,
				message,
			},
			item::Error::Store(source) => Self::Store(source),
		}
	}
}

impl From<store::Error> for Error {
	fn from(error: store::Error) -> Self {
		Self::Store(error)
	}
}
