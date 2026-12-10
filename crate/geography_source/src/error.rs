use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Decode { what: String, message: String },
	DuplicateAlpha3(String),
	DuplicateEntry(String),
	Encode { what: String, message: String },
	Entry { id: String, message: String },
	Fetch(transport::Error),
	Pew(String),
	Review(String),
	Store(store::Error),
}

impl Error {
	pub(crate) fn decode(what: &str) -> impl Fn(serde_json::Error) -> Self {
		move |error| Self::Decode {
			what: what.to_owned(),
			message: error.to_string(),
		}
	}
}

impl From<store::Error> for Error {
	fn from(error: store::Error) -> Self {
		Self::Store(error)
	}
}

impl From<transport::Error> for Error {
	fn from(error: transport::Error) -> Self {
		Self::Fetch(error)
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Decode { what, message } => write!(f, "{what}: bad body: {message}"),
			Self::DuplicateAlpha3(alpha_3) => write!(f, "wikidata: {alpha_3} on several items"),
			Self::DuplicateEntry(id) => write!(f, "two Wikidata rows map to entry {id}"),
			Self::Encode { what, message } => write!(f, "{what}: cannot encode: {message}"),
			Self::Entry { id, message } => write!(f, "{id}: {message}"),
			Self::Fetch(source) => write!(f, "{source}"),
			Self::Pew(message) => write!(f, "Pew CSV: {message}"),
			Self::Review(message) => write!(f, "review: {message}"),
			Self::Store(source) => write!(f, "{source}"),
		}
	}
}
