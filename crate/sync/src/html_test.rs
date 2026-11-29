use crate::html::{field_text, html_from_text, text_from_html};

#[test]
fn escapes_markup() {
	assert_eq!(html_from_text("a < b & c"), "a &lt; b &amp; c");
}

#[test]
fn newline_becomes_br() {
	assert_eq!(html_from_text("a\nb"), "a<br>b");
}

#[test]
fn phone_edit_reads_as_plain_text() {
	assert_eq!(
		text_from_html("<div>Named after Germany</div><div>by Winkler&nbsp;1886</div>"),
		"Named after Germany\nby Winkler 1886"
	);
}

#[test]
fn strips_unknown_tags() {
	assert_eq!(text_from_html("<b>x</b>"), "x");
}

#[test]
fn br_tag_variants_become_newline() {
	assert_eq!(text_from_html("a<br/>b<BR class=\"x\">c"), "a\nb\nc");
}

#[test]
fn unclosed_tag_is_dropped() {
	assert_eq!(text_from_html("a<b"), "a");
}

#[test]
fn quotes_decode() {
	assert_eq!(text_from_html("&quot;x&#39;s&quot;"), "\"x's\"");
}

#[test]
fn text_round_trips_through_html() {
	for text in ["a<b", "line\nline", "W\u{f6}hler & co", "&lt; raw"] {
		assert_eq!(text_from_html(&html_from_text(text)), text);
	}
}

#[test]
fn bare_less_than_stays_text() {
	assert_eq!(text_from_html("pH < 7"), "pH < 7");
}

#[test]
fn bare_less_than_before_real_tag() {
	assert_eq!(text_from_html("1 < 2 <b>x</b>"), "1 < 2 x");
}

#[test]
fn less_than_digit_stays_text() {
	assert_eq!(text_from_html("x <5 > y"), "x <5 > y");
}

#[test]
fn comment_and_closing_tags_are_dropped() {
	assert_eq!(text_from_html("a<!-- c -->b</i>"), "ab");
}

#[test]
fn numeric_entities_decode() {
	assert_eq!(text_from_html("W&#246;hler &#x27;&#X41;"), "W\u{f6}hler 'A");
}

#[test]
fn apos_decodes() {
	assert_eq!(text_from_html("it&apos;s"), "it's");
}

#[test]
fn unknown_entity_stays_literal() {
	assert_eq!(
		text_from_html("&foo; &#xD800; &#zz; &#x;"),
		"&foo; &#xD800; &#zz; &#x;"
	);
}

#[test]
fn lone_ampersand_stays() {
	assert_eq!(text_from_html("a & b; c &"), "a & b; c &");
}

#[test]
fn entity_decode_is_single_pass() {
	assert_eq!(text_from_html("&amp;lt;"), "&lt;");
}

#[test]
fn div_wrapped_br_is_blank_line() {
	assert_eq!(text_from_html("a<div><br></div><div>b</div>"), "a\n\nb");
}

#[test]
fn nested_divs_make_one_break() {
	assert_eq!(
		text_from_html("<div><div>a</div></div><div>b</div>"),
		"a\nb"
	);
}

#[test]
fn br_last_in_div_keeps_trailing_newline() {
	assert_eq!(text_from_html("<div>a<br></div>"), "a\n");
}

#[test]
fn raw_newline_is_a_space() {
	assert_eq!(text_from_html("a\nb<b>\n</b>c"), "a b c");
}

#[test]
fn greater_than_decodes() {
	assert_eq!(text_from_html("a &gt; b"), "a > b");
}

#[test]
fn field_text_drops_trailing_newline() {
	assert_eq!(field_text("<div>a</div><div>b</div><br>"), "a\nb");
}
