use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Decode(String),
	Fetch(transport::Error),
	Item(item::Error),
	NotFound(String),
	Store(store::Error),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Decode(message) => write!(f, "bad Commons body: {message}"),
			Self::Fetch(source) => write!(f, "{source}"),
			Self::Item(source) => write!(f, "{source}"),
			Self::NotFound(title) => write!(f, "{title}: not on Commons"),
			Self::Store(source) => write!(f, "{source}"),
		}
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
