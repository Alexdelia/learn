use core::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
	Body { message: String, url: String },
	Status { code: u16, url: String },
	Unreachable { message: String, url: String },
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Body { message, url } => write!(f, "{url}: body: {message}"),
			Self::Status { code, url } => write!(f, "{url}: status {code}"),
			Self::Unreachable { message, url } => write!(f, "{url}: unreachable: {message}"),
		}
	}
}
