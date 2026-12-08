use core::fmt;
use core::num::TryFromIntError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Decode(String),
	Fetch(transport::Error),
	Image(String),
	Item(item::Error),
	NotFound(String),
	Store(store::Error),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Decode(message) => write!(f, "bad Commons body: {message}"),
			Self::Fetch(source) => write!(f, "{source}"),
			Self::Image(message) => write!(f, "bad image: {message}"),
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

impl From<imagequant::Error> for Error {
	fn from(error: imagequant::Error) -> Self {
		Self::Image(error.to_string())
	}
}

impl From<jpeg_encoder::EncodingError> for Error {
	fn from(error: jpeg_encoder::EncodingError) -> Self {
		Self::Image(error.to_string())
	}
}

impl From<png::DecodingError> for Error {
	fn from(error: png::DecodingError) -> Self {
		Self::Image(error.to_string())
	}
}

impl From<png::EncodingError> for Error {
	fn from(error: png::EncodingError) -> Self {
		Self::Image(error.to_string())
	}
}

impl From<TryFromIntError> for Error {
	fn from(error: TryFromIntError) -> Self {
		Self::Image(error.to_string())
	}
}
