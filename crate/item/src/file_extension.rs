use std::ffi::OsStr;
use std::path::Path;

#[must_use]
pub fn file_extension(file: &str) -> &str {
	Path::new(file)
		.extension()
		.and_then(OsStr::to_str)
		.unwrap_or_default()
}
