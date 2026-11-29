use html_text::text_from_html;

#[must_use]
pub(crate) fn field_text(html: &str) -> String {
	trim_newline(&text_from_html(html)).to_owned()
}

#[must_use]
pub(crate) fn trim_newline(text: &str) -> &str {
	text.trim_end_matches('\n')
}
