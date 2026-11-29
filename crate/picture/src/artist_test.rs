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
