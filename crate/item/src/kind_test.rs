use crate::kind::Kind;

#[test]
fn display_is_lowercase() {
	assert_eq!(Kind::Element.to_string(), "element");
}

#[test]
fn parses_from_lowercase_text() {
	assert_eq!("element".parse(), Ok(Kind::Element));
	assert_eq!("gas".parse::<Kind>(), Err("unknown kind gas".to_owned()));
}

#[test]
fn alloy_is_unknown_kind() {
	assert_eq!(
		"alloy".parse::<Kind>(),
		Err("unknown kind alloy".to_owned())
	);
}
