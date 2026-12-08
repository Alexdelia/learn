use crate::error::Error;

impl From<item::Error> for Error {
	fn from(error: item::Error) -> Self {
		match error {
			item::Error::Parse { message, what } => Self::Parse {
				file: what,
				message,
			},
			item::Error::Store(source) => Self::Store(source),
		}
	}
}
