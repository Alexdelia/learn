use html_text::html_from_text;

#[must_use]
pub(crate) fn line_field(text_list: &[String]) -> String {
	text_list
		.iter()
		.map(|text| html_from_text(text))
		.collect::<Vec<String>>()
		.join("\n")
}
