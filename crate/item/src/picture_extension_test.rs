use crate::picture_extension::{
	JPEG_EXTENSION, JPG_EXTENSION, PNG_EXTENSION, SVG_EXTENSION, is_standard_extension,
};

#[test]
fn extension_are_lowercase_file_suffix() {
	assert_eq!(
		[JPEG_EXTENSION, JPG_EXTENSION, PNG_EXTENSION, SVG_EXTENSION],
		["jpeg", "jpg", "png", "svg"]
	);
}

#[test]
fn lowercase_extension_is_standard() {
	for extension in ["svg", "png", "jpg", "webp", "mp4"] {
		assert!(is_standard_extension(extension), "{extension}");
	}
}

#[test]
fn jpeg_uppercase_and_empty_are_not_standard() {
	for extension in ["", "jpeg", "PNG", "sv-g"] {
		assert!(!is_standard_extension(extension), "{extension}");
	}
}
