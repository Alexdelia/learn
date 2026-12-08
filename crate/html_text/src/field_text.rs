use crate::text_from_html::text_from_html;

#[must_use]
pub fn field_text(html: &str) -> String {
	trim_newline(&text_from_html(html)).to_owned()
}

#[must_use]
pub fn trim_newline(text: &str) -> &str {
	text.trim_end_matches('\n')
}
