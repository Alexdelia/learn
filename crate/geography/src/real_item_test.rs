use std::path::Path;

use store::Store;

use crate::load::load_all;

const MODEL: &str = "learn-geography";

#[test]
fn every_geography_entry_is_valid() {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../geography");

	let view_list = load_all(&Store::new(root), MODEL);

	assert_eq!(view_list.as_ref().err(), None);
	let id_list: Vec<String> = view_list
		.unwrap_or_default()
		.into_iter()
		.map(|view| view.id)
		.collect();
	assert_ne!(id_list, Vec::<String>::new());
}
