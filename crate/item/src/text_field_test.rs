use std::collections::HashSet;

use crate::text_field::TextField;

#[test]
fn all_holds_every_field_once() {
	let name_set: HashSet<&str> = TextField::ALL
		.iter()
		.map(|field| field.note_name())
		.collect();

	assert_eq!(name_set.len(), 11);
}

#[test]
fn note_name_is_snake_case() {
	assert_eq!(TextField::Name.note_name(), "name");
	assert_eq!(TextField::NameOrigin.note_name(), "name_origin");
	assert_eq!(TextField::DiscoveryWhere.note_name(), "discovery_where");
	assert_eq!(TextField::Caption.note_name(), "caption");
}

#[test]
fn required_fields_are_name_hook_caption() {
	let required_list: Vec<TextField> = TextField::ALL
		.into_iter()
		.filter(|field| field.required())
		.collect();

	assert_eq!(
		required_list,
		[TextField::Name, TextField::Hook, TextField::Caption]
	);
}
