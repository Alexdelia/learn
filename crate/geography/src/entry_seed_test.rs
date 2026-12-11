extern crate alloc;

use alloc::collections::BTreeSet;

use crate::entry_seed::entry_seed;
use crate::item::parse_item;
use crate::kind::Kind;
use crate::validate::{Problem, validate};

#[test]
fn seed_is_todo_country_named_by_label() {
	let text = entry_seed("cote_d_ivoire", "C\u{f4}te d'Ivoire").to_string();

	let item = parse_item(&text).unwrap();

	assert_eq!(item.id, "cote_d_ivoire");
	assert_eq!(item.kind, Kind::Country);
	assert_eq!(item.tag_list, vec!["todo"]);
	assert_eq!(item.name.official, "C\u{f4}te d'Ivoire");
}

#[test]
fn seed_has_no_problem() {
	let text = entry_seed("france", "France").to_string();

	let item = parse_item(&text).unwrap();

	assert_eq!(
		validate(&item, "france", &BTreeSet::new()),
		Vec::<Problem>::new()
	);
}
