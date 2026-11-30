use crate::error::Error;

pub trait Channel {
	fn exchange(&self, line: &str) -> Result<String, Error>;
}
