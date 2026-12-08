use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Decode {
		id: String,
		message: String,
	},
	Fetch {
		id: String,
		source: transport::Error,
	},
	Item(item::Error),
	Parse(String),
	Store(store::Error),
}

impl Error {
	pub(crate) fn parse(message: &impl fmt::Display) -> Self {
		Self::Parse(message.to_string())
	}
}

impl From<item::Error> for Error {
	fn from(error: item::Error) -> Self {
		if let item::Error::Store(source) = error {
			Self::Store(source)
		} else {
			Self::Item(error)
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Decode { id, message } => write!(f, "{id}: bad pageview body: {message}"),
			Self::Fetch { id, source } => write!(f, "{id}: {source}"),
			Self::Item(source) => write!(f, "{source}"),
			Self::Parse(message) => write!(f, "rank.tsv: {message}"),
			Self::Store(source) => write!(f, "{source}"),
		}
	}
}
