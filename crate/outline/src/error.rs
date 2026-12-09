use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Decode(String),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Decode(message) => write!(f, "geojson: {message}"),
		}
	}
}
