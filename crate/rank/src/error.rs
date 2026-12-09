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
	Parse(String),
	Store(store::Error),
}

impl Error {
	pub(crate) fn parse(message: &impl fmt::Display) -> Self {
		Self::Parse(message.to_string())
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Decode { id, message } => write!(f, "{id}: bad pageview body: {message}"),
			Self::Fetch { id, source } => write!(f, "{id}: {source}"),
			Self::Parse(message) => write!(f, "rank.tsv: {message}"),
			Self::Store(source) => write!(f, "{source}"),
		}
	}
}
