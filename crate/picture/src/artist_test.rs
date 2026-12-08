use crate::artist::clean;

#[test]
fn strips_tags_decodes_entities_and_collapses_space() {
	let html = "<p> Jane &amp; <b>Joe</b>\n  &lt;x&gt; &quot;q&quot; &#39;s&#39; &#x41;&#66; &bogus; &amp</p><br";

	assert_eq!(clean(html), "Jane & Joe <x> \"q\" 's' AB &bogus; &amp");
}

#[test]
fn bad_numeric_entity_is_kept() {
	assert_eq!(clean("a &#xZZ; &#1114112; b"), "a &#xZZ; &#1114112; b");
}

#[test]
fn talk_link_text_dropped() {
	let html = "<a href=\"//commons.wikimedia.org/wiki/User:Pixelmaniac_pictures\" title=\"User:Pixelmaniac pictures\">Pixelmaniac pictures</a> (<a href=\"//commons.wikimedia.org/wiki/User_talk:Pixelmaniac_pictures\" title=\"User talk:Pixelmaniac pictures\"><span class=\"signature-talk\">Leave a reply</span></a>)";

	assert_eq!(clean(html), "Pixelmaniac pictures");
}

#[test]
fn parenthesised_text_without_talk_link_kept() {
	assert_eq!(clean("Jane Doe (photographer)"), "Jane Doe (photographer)");
}

#[test]
fn bare_less_than_kept() {
	assert_eq!(clean("1 < 2 by Jane <b>Doe</b>"), "1 < 2 by Jane Doe");
}

#[test]
fn nbsp_decoded() {
	assert_eq!(clean("Jane&nbsp;Doe"), "Jane Doe");
}

#[test]
fn unknown_author_not_doubled() {
	let html = "Unknown author<span style=\"display: none;\">Unknown author</span>";

	assert_eq!(clean(html), "Unknown author");
}

#[test]
fn visible_style_kept() {
	assert_eq!(clean("A<span style=\"color: red\">B</span>"), "AB");
}

fn hidden(tag: &str) -> String {
	format!("{tag} style=\"display:none\"")
}

#[test]
fn hidden_open_without_close_keeps_rest() {
	assert_eq!(
		clean(&format!("A<span {}>B", "style=\"display:none\"")),
		"AB"
	);
}

#[test]
fn hidden_void_tag_keeps_rest() {
	assert_eq!(clean(&format!("A<{}>B", hidden("br"))), "AB");
}

#[test]
fn hidden_self_closing_keeps_rest() {
	assert_eq!(clean(&format!("A<{}/>B</span>C", hidden("span"))), "ABC");
}

#[test]
fn close_tag_matched_case_insensitively() {
	assert_eq!(clean(&format!("A<{}>X</SPAN>B", hidden("span"))), "AB");
}

#[test]
fn close_tag_with_space() {
	assert_eq!(clean(&format!("A<{}>X</span >B", hidden("span"))), "AB");
}

#[test]
fn bare_less_than_before_hidden_tag() {
	assert_eq!(
		clean(&format!("1 < 2 <{}>x</span> Jane", hidden("span"))),
		"1 < 2 Jane"
	);
}

#[test]
fn nested_same_name_inside_hidden_dropped() {
	assert_eq!(
		clean(&format!("A<{}><span>a</span>b</span>C", hidden("span"))),
		"AC"
	);
}

#[test]
fn spaced_and_uppercase_style_is_hidden() {
	for style in ["display :none", "DISPLAY:NONE", "color:red; display:  none"] {
		let html = format!("A<span style=\"{style}\">X</span>B");

		assert_eq!(clean(&html), "AB", "{style}");
	}
}

#[test]
fn title_mentioning_display_none_is_visible() {
	assert_eq!(clean("A<span title=\"display:none\">X</span>B"), "AXB");
}

#[test]
fn style_single_quoted() {
	assert_eq!(clean("A<span style='display:none'>X</span>B"), "AB");
}

#[test]
fn unquoted_style_is_hidden() {
	assert_eq!(clean("A<span style=display:none>X</span>B"), "AB");
}

#[test]
fn other_tags_inside_hidden_dropped() {
	assert_eq!(
		clean(&format!("A<{}><b>x</b></span>B", hidden("span"))),
		"AB"
	);
}

#[test]
fn style_without_value_is_visible() {
	assert_eq!(clean("A<span style>X</span>B"), "AXB");
}

#[test]
fn unterminated_tag_inside_hidden_keeps_rest() {
	assert_eq!(clean(&format!("A<{}>X<b", hidden("span"))), "AX");
}

#[test]
fn newline_before_style_is_hidden() {
	assert_eq!(clean("A<span\nstyle=\"display:none\">X</span>B"), "AB");
}

#[test]
fn style_word_in_title_before_real_style() {
	assert_eq!(
		clean("A<span title=\"a style b\" style=\"display:none\">X</span>B"),
		"AB"
	);
}

#[test]
fn style_inside_word_is_not_attribute() {
	assert_eq!(clean("A<span data-style=\"display:none\">X</span>B"), "AXB");
}

#[test]
fn bare_less_than_inside_hidden_dropped() {
	assert_eq!(clean("A<span style=\"display:none\">a < b</span>C"), "AC");
}
