use std::path::Path;

use store::Store;

use crate::load::load_all;

#[test]
fn every_real_item_is_valid() {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../chemistry");
	assert_eq!(load_all(&Store::new(root)).err(), None);
}
