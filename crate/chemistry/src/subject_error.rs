use subject::Error;

pub(crate) fn subject_error(error: item::Error) -> Error {
	match error {
		item::Error::Parse { message, what } => Error::Parse {
			file: what,
			message,
		},
		item::Error::Store(source) => Error::Store(source),
	}
}
