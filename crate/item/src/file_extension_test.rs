use crate::file_extension::file_extension;

#[test]
fn extension_is_the_suffix_after_the_last_dot() {
	assert_eq!(file_extension("picture-1.tar.png"), "png");
}

#[test]
fn file_without_extension_gives_empty() {
	assert_eq!(file_extension("picture-3"), "");
}
