use crate::kind::Kind;

#[test]
fn display_is_lowercase() {
	assert_eq!(Kind::Element.to_string(), "element");
	assert_eq!(Kind::Alloy.to_string(), "alloy");
}

#[test]
fn element_sorts_before_alloy() {
	assert!(Kind::Element < Kind::Alloy);
}

#[test]
fn parses_from_lowercase_text() {
	assert_eq!("element".parse(), Ok(Kind::Element));
	assert_eq!("alloy".parse(), Ok(Kind::Alloy));
	assert_eq!("gas".parse::<Kind>(), Err("unknown kind gas".to_owned()));
}
