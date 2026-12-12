use crate::clean_input::clean;

#[test]
fn tab_becomes_space() {
	assert_eq!(clean("a\tb"), "a b");
}

#[test]
fn newline_becomes_space() {
	assert_eq!(clean("a\nb"), "a b");
}

#[test]
fn other_control_char_becomes_space() {
	assert_eq!(clean("a\u{0}b\u{7f}c\u{85}d"), "a b c d");
}

#[test]
fn plain_text_is_unchanged() {
	assert_eq!(clean("T\u{fc}rkiye, Spain"), "T\u{fc}rkiye, Spain");
}
