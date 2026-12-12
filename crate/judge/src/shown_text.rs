pub(crate) fn shown_text(typed: &str) -> String {
	typed
		.trim_matches(|letter: char| letter.is_whitespace() || letter == ',')
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}
