pub(crate) fn html_escape(text: &str) -> String {
	text.chars()
		.map(|character| match character {
			'&' => "&amp;".to_owned(),
			'<' => "&lt;".to_owned(),
			'>' => "&gt;".to_owned(),
			'"' => "&quot;".to_owned(),
			'\'' => "&#39;".to_owned(),
			other => other.to_string(),
		})
		.collect()
}
