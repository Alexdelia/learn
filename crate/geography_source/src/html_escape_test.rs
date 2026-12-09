use crate::html_escape::html_escape;

#[test]
fn escapes_markup_characters() {
	assert_eq!(
		html_escape("<a href=\"x\">R&D's</a>"),
		"&lt;a href=&quot;x&quot;&gt;R&amp;D&#39;s&lt;/a&gt;"
	);
}
