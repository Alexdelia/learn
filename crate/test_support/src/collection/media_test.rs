use anki::Collection as _;

use crate::collection::FakeCollection;

#[test]
fn media_round_trip() {
	let fake = FakeCollection::new();
	assert_eq!(fake.retrieve_media_file("a.jpg").unwrap(), None);
	fake.store_media_file("a.jpg", b"hi").unwrap();
	assert_eq!(
		fake.retrieve_media_file("a.jpg").unwrap(),
		Some(b"hi".to_vec())
	);
}
