extern crate alloc;

use alloc::collections::BTreeMap;

use crate::card_rule::makes_card;

fn field(value: &str) -> BTreeMap<String, String> {
	BTreeMap::from([("symbol".to_owned(), value.to_owned())])
}

#[test]
fn unguarded_front_always_makes_card() {
	assert!(makes_card("{{name}}", &field("")));
	assert!(makes_card("{{#symbol", &field("")));
}

#[test]
fn guarded_front_needs_its_field() {
	let front = "\n{{#symbol}}{{symbol}}{{/symbol}}";

	assert!(makes_card(front, &field("Fe")));
	assert!(!makes_card(front, &field("")));
	assert!(!makes_card("{{#number}}x{{/number}}", &field("Fe")));
}
