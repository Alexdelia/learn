use crate::decode_entity::decode_entity;

#[test]
fn named_entities_decode() {
	assert_eq!(
		decode_entity("&amp; &apos; &gt; &lt; &nbsp; &quot;"),
		"& ' > <   \""
	);
}

#[test]
fn numeric_entities_decode() {
	assert_eq!(decode_entity("W&#246;hler &#x27;&#X41;"), "W\u{f6}hler 'A");
}

#[test]
fn unknown_entity_stays_literal() {
	assert_eq!(
		decode_entity("&foo; &#xD800; &#zz; &#x; &#1114112;"),
		"&foo; &#xD800; &#zz; &#x; &#1114112;"
	);
}

#[test]
fn lone_ampersand_stays() {
	assert_eq!(decode_entity("a & b; c &"), "a & b; c &");
}

#[test]
fn entity_decode_is_single_pass() {
	assert_eq!(decode_entity("&amp;lt;"), "&lt;");
}
