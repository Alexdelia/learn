extern crate alloc;

use alloc::collections::BTreeMap;

use store::Store;
use subject::Subject as _;

use crate::geography::Geography;

#[test]
fn hand_made_note_is_not_added() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let field = BTreeMap::from([("id".to_owned(), "france".to_owned())]);

	assert_eq!(
		Geography.adopt(&store, &field).unwrap(),
		Err("geography entries are created in the repo".to_owned())
	);
}
