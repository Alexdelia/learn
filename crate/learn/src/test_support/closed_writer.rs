use std::io::{self, Write};

pub(crate) struct ClosedWriter;

impl Write for ClosedWriter {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
		Err(io::Error::other("closed"))
	}
}
