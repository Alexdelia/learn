extern crate alloc;

use alloc::collections::BTreeMap;

use item::Kind;
use subject::ItemView;

use crate::view_kind::view_kind;

fn view(field: &[(&str, &str)]) -> ItemView {
	ItemView {
		field: field
			.iter()
			.map(|pair| (pair.0.to_owned(), pair.1.to_owned()))
			.collect::<BTreeMap<_, _>>(),
		id: "x".to_owned(),
		media_list: Vec::new(),
		tag_list: Vec::new(),
		text: String::new(),
	}
}

#[test]
fn kind_field_is_parsed() {
	assert_eq!(view_kind(&view(&[("kind", "alloy")])), Kind::Alloy);
	assert_eq!(view_kind(&view(&[("kind", "element")])), Kind::Element);
}

#[test]
fn missing_or_unknown_kind_is_element() {
	assert_eq!(view_kind(&view(&[])), Kind::Element);
	assert_eq!(view_kind(&view(&[("kind", "plasma")])), Kind::Element);
}
