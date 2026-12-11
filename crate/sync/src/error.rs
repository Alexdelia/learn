use core::fmt;

const MISMATCH_HINT: &str = "; see learn sync --help, \"Note type changed\"";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Anki(anki::Error),
	Dirty {
		dir_list: Vec<String>,
		line_list: Vec<String>,
	},
	DuplicateNote {
		count: usize,
		id: String,
	},
	EditedNoteId {
		dir: String,
		id: String,
		item: String,
	},
	EveryNoteMissing(String),
	FieldMismatch {
		expected: Vec<String>,
		found: Vec<String>,
	},
	Git(String),
	Parse {
		file: String,
		message: String,
	},
	Setting(setting::Error),
	Store(store::Error),
	Subject(subject::Error),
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
			Self::Dirty {
				dir_list,
				line_list,
			} => write!(
				f,
				"{} has uncommitted changes, commit it first:\n{}",
				dir_phrase(&dir_list),
				line_list.join("\n")
			),
			Self::DuplicateNote { count, id } => {
				write!(f, "{count} Anki notes have id {id}: delete one in Anki")
			}
			Self::EditedNoteId { dir, id, item } => write!(
				f,
				"{dir}: note id \"{id}\" looks like item {item}: fix its id field in Anki; nothing changed"
			),
			Self::EveryNoteMissing(dir) => write!(
				f,
				"every {dir} note is missing in Anki: wrong collection or deleted note type; nothing changed{MISMATCH_HINT}"
			),
			Self::FieldMismatch { expected, found } => write!(
				f,
				"note type fields differ: expected [{}], found [{}]{MISMATCH_HINT}",
				expected.join(", "),
				found.join(", ")
			),
			Self::Git(message) => write!(f, "git: {message}"),
			Self::Parse { file, message } => write!(f, "{file}: {message}"),
			Self::Setting(source) => write!(f, "{source}"),
			Self::Store(source) => write!(f, "{source}"),
			Self::Subject(source) => write!(f, "{source}"),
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

impl From<setting::Error> for Error {
	fn from(error: setting::Error) -> Self {
		Self::Setting(error)
	}
}

impl From<subject::Error> for Error {
	fn from(error: subject::Error) -> Self {
		Self::Subject(error)
	}
}

impl From<store::Error> for Error {
	fn from(error: store::Error) -> Self {
		Self::Store(error)
	}
}

fn dir_phrase(dir_list: &[String]) -> String {
	let mut label_list: Vec<String> = dir_list.iter().map(|dir| format!("{dir}/")).collect();
	let last = label_list.pop().unwrap_or_default();
	if label_list.is_empty() {
		last
	} else {
		format!("{} or {last}", label_list.join(", "))
	}
}
