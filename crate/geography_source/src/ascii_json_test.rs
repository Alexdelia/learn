use crate::ascii_json::ascii_escaped;

#[test]
fn ascii_text_unchanged() {
	assert_eq!(
		ascii_escaped("{\"label\": \"France\"}"),
		"{\"label\": \"France\"}"
	);
}

#[test]
fn non_ascii_escaped_as_utf16_unit() {
	assert_eq!(ascii_escaped("\"\u{20ac}\""), "\"\\u20ac\"");
}

#[test]
fn astral_character_escaped_as_surrogate_pair() {
	assert_eq!(ascii_escaped("\u{1d11e}"), "\\ud834\\udd1e");
}

#[test]
fn escaped_json_reads_back_identical() {
	let text = serde_json::to_string("C\u{f4}te d'Ivoire \u{20b2} \u{1d11e}").unwrap();

	let read: String = serde_json::from_str(&ascii_escaped(&text)).unwrap();

	assert_eq!(read, "C\u{f4}te d'Ivoire \u{20b2} \u{1d11e}");
}
