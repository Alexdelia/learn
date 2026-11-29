use crate::strip_tag::strip_tag;

#[test]
fn strips_unknown_tags() {
	assert_eq!(strip_tag("<b>x</b>"), "x");
}

#[test]
fn br_tag_variants_become_newline() {
	assert_eq!(strip_tag("a<br/>b<BR class=\"x\">c"), "a\nb\nc");
}

#[test]
fn unclosed_tag_is_dropped() {
	assert_eq!(strip_tag("a<b"), "a");
}

#[test]
fn bare_less_than_stays_text() {
	assert_eq!(strip_tag("pH < 7"), "pH < 7");
}

#[test]
fn bare_less_than_before_real_tag() {
	assert_eq!(strip_tag("1 < 2 <b>x</b>"), "1 < 2 x");
}

#[test]
fn less_than_digit_stays_text() {
	assert_eq!(strip_tag("x <5 > y"), "x <5 > y");
}

#[test]
fn comment_and_closing_tags_are_dropped() {
	assert_eq!(strip_tag("a<!-- c -->b</i>"), "ab");
}

#[test]
fn div_wrapped_br_is_blank_line() {
	assert_eq!(strip_tag("a<div><br></div><div>b</div>"), "a\n\nb");
}

#[test]
fn nested_divs_make_one_break() {
	assert_eq!(strip_tag("<div><div>a</div></div><div>b</div>"), "a\nb");
}

#[test]
fn paragraph_starts_a_line() {
	assert_eq!(strip_tag("a<p>b</p>"), "a\nb");
}

#[test]
fn br_last_in_div_keeps_trailing_newline() {
	assert_eq!(strip_tag("<div>a<br></div>"), "a\n");
}

#[test]
fn raw_newline_is_a_space() {
	assert_eq!(strip_tag("a\nb<b>\n</b>c"), "a b c");
}

#[test]
fn entity_is_left_for_decoding() {
	assert_eq!(strip_tag("a &amp; b"), "a &amp; b");
}
