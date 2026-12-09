use crate::error::Error;

impl From<rank::Error> for Error {
	fn from(error: rank::Error) -> Self {
		Self::Load(error.to_string())
	}
}
