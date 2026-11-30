use process::Pipe;

use crate::channel::Channel;
use crate::error::Error;

impl Channel for Pipe {
	fn exchange(&self, line: &str) -> Result<String, Error> {
		Self::exchange(self, line).map_err(|error| Error::Bridge(error.to_string()))
	}
}
