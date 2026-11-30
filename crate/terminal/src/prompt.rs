use std::io;

pub trait Prompt {
	fn ask(&self, label: &str) -> io::Result<String>;
	fn ask_secret(&self, label: &str) -> io::Result<String>;
}
