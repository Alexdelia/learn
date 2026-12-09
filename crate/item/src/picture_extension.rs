pub const JPEG_EXTENSION: &str = "jpeg";
pub const JPG_EXTENSION: &str = "jpg";
pub const PNG_EXTENSION: &str = "png";
pub const SVG_EXTENSION: &str = "svg";

#[must_use]
pub fn is_standard_extension(extension: &str) -> bool {
	!extension.is_empty()
		&& extension != JPEG_EXTENSION
		&& extension
			.chars()
			.all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit())
}
