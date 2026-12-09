use std::io::{self, Write};

pub(crate) struct RefusingWriter {
	pub refused: &'static str,
}

impl Write for RefusingWriter {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		if String::from_utf8_lossy(buf).contains(self.refused) {
			Err(io::Error::other("refused"))
		} else {
			Ok(buf.len())
		}
	}
}
