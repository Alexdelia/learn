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
	ParentLimit {
		key: String,
		value: i64,
		subject_list: Vec<(String, i64)>,
		minimum: i64,
	},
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
			} => f.write_str(&dirty_text(&dir_list, &line_list)),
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
			Self::FieldMismatch { expected, found } => f.write_str(&note_type_diff(
				"note type fields differ",
				&expected,
				&found,
			)),
			Self::Git(message) => write!(f, "git: {message}"),
			Self::ParentLimit {
				key,
				value,
				subject_list,
				minimum,
			} => f.write_str(&parent_limit_text(&key, value, &subject_list, minimum)),
			Self::Parse { file, message } => write!(f, "{file}: {message}"),
			Self::Setting(source) => write!(f, "{source}"),
			Self::Store(source) => write!(f, "{source}"),
			Self::Subject(source) => write!(f, "{source}"),
			Self::TemplateMismatch { expected, found } => f.write_str(&note_type_diff(
				"note type card templates differ",
				&expected,
				&found,
			)),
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

fn dirty_text(dir_list: &[String], line_list: &[String]) -> String {
	format!(
		"{} has uncommitted changes, commit it first:\n{}",
		dir_phrase(dir_list),
		line_list.join("\n")
	)
}

fn note_type_diff(prefix: &str, expected: &[String], found: &[String]) -> String {
	format!(
		"{prefix}: expected [{}], found [{}]{MISMATCH_HINT}",
		expected.join(", "),
		found.join(", ")
	)
}

fn parent_limit_text(
	key: &str,
	value: i64,
	subject_list: &[(String, i64)],
	minimum: i64,
) -> String {
	let mut subject_text = String::new();
	for (index, entry) in subject_list.iter().enumerate() {
		if index > 0 {
			subject_text.push_str(" + ");
		}
		subject_text.push_str(&entry.0);
		subject_text.push(' ');
		subject_text.push_str(&entry.1.to_string());
	}
	format!(
		"learn: {key} {value} is below the sum of subject limits {minimum} ({subject_text}): raise {key} to at least {minimum}; see learn sync --help, \"Parent deck limits\""
	)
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
