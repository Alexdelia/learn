use crate::field_text::{field_text, trim_newline};

#[test]
fn field_text_drops_trailing_newline() {
	assert_eq!(field_text("<div>a</div><div>b</div><br>"), "a\nb");
}

#[test]
fn trim_newline_keeps_inner_newline() {
	assert_eq!(trim_newline("a\nb\n\n"), "a\nb");
}
