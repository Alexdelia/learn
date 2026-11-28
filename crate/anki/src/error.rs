use core::fmt;

use crate::endpoint::URL;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Anki(String),
	Decode(String),
	Transport(transport::Error),
	Unreachable,
}

impl Error {
	pub(crate) fn decode(message: &impl fmt::Display) -> Self {
		Self::Decode(message.to_string())
	}

	pub(crate) fn from_transport(source: transport::Error) -> Self {
		if matches!(&source, transport::Error::Unreachable { url: _url }) {
			Self::Unreachable
		} else {
			Self::Transport(source)
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Anki(message) => write!(f, "Anki: {message}"),
			Self::Decode(message) => write!(f, "Anki reply: {message}"),
			Self::Transport(source) => write!(f, "{source}"),
			Self::Unreachable => {
				write!(
					f,
					"Anki not reachable at {URL}: start Anki from the dev shell"
				)
			}
		}
	}
}
