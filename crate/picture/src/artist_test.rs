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
