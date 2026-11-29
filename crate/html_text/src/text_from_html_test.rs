use crate::html_from_text::html_from_text;
use crate::text_from_html::text_from_html;

#[test]
fn phone_edit_reads_as_plain_text() {
	assert_eq!(
		text_from_html("<div>Named after Germany</div><div>by Winkler&nbsp;1886</div>"),
		"Named after Germany\nby Winkler 1886"
	);
}

#[test]
fn text_round_trips_through_html() {
	for text in ["a<b", "line\nline", "W\u{f6}hler & co", "&lt; raw"] {
		assert_eq!(text_from_html(&html_from_text(text)), text);
	}
}

#[test]
fn entity_decode_is_single_pass() {
	assert_eq!(text_from_html("&amp;lt;"), "&lt;");
}

#[test]
fn entity_spelled_by_tags_is_not_decoded_twice() {
	assert_eq!(text_from_html("&amp;<b>lt;</b>"), "&lt;");
}
