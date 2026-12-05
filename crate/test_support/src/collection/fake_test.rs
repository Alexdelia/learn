use anki::Collection as _;

use crate::collection::FakeCollection;

#[test]
fn debug_names_type() {
	assert!(format!("{:?}", FakeCollection::new()).starts_with("FakeCollection"));
}

#[test]
fn default_is_new() {
	assert_eq!(
		FakeCollection::default().model_names().unwrap(),
		Vec::<String>::new()
	);
}
