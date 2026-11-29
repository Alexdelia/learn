use crate::html_from_text::html_from_text;

#[test]
fn escapes_markup() {
	assert_eq!(html_from_text("a < b & c > d"), "a &lt; b &amp; c &gt; d");
}

#[test]
fn newline_becomes_br() {
	assert_eq!(html_from_text("a\nb"), "a<br>b");
}
