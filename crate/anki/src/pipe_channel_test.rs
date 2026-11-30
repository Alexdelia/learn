use std::path::Path;

use process::Pipe;

use crate::channel::Channel;
use crate::error::Error;

#[test]
fn pipe_error_becomes_bridge_error() {
	let pipe = Pipe::new("no-such-program-x", &[], Path::new("."));

	let error = Channel::exchange(&pipe, "{}").unwrap_err();

	assert!(matches!(error, Error::Bridge(text) if !text.is_empty()));
}
