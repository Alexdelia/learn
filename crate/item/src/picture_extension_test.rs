use crate::picture_extension::{JPEG_EXTENSION, JPG_EXTENSION, PNG_EXTENSION, SVG_EXTENSION};

#[test]
fn extension_are_lowercase_file_suffix() {
	assert_eq!(
		[JPEG_EXTENSION, JPG_EXTENSION, PNG_EXTENSION, SVG_EXTENSION],
		["jpeg", "jpg", "png", "svg"]
	);
}
