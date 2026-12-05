use anki::{Collection as _, Error};

use crate::collection::FakeCollection;
use crate::collection::test_support::{bridge_down, ready, template};

#[test]
fn sync_is_counted() {
	let fake = FakeCollection::new();
	fake.sync().unwrap();
	fake.sync().unwrap();
	assert_eq!(fake.sync_count(), 2);
}

#[test]
fn sync_with_upload_is_counted_apart_from_sync() {
	let fake = FakeCollection::new();
	assert_eq!(fake.upload_count(), 0);

	fake.sync_with_upload().unwrap();

	assert_eq!(fake.upload_count(), 1);
	assert_eq!(fake.sync_count(), 0);
}

#[test]
fn schema_change_is_unsynced_until_upload() {
	let fake = ready();
	assert_eq!(fake.has_unsynced_schema_change(), Ok(false));

	fake.add_model_field("Chem", "variant").unwrap();

	assert_eq!(fake.has_unsynced_schema_change(), Ok(true));
	assert!(matches!(fake.sync(), Err(Error::FullSyncNeeded(_))));
	assert_eq!(fake.sync_count(), 0);
	fake.sync_with_upload().unwrap();
	assert_eq!(fake.has_unsynced_schema_change(), Ok(false));
	assert_eq!(fake.sync(), Ok(()));
}

#[test]
fn template_add_is_an_unsynced_schema_change() {
	let fake = ready();

	fake.add_model_template("Chem", &template("extra")).unwrap();

	assert_eq!(fake.has_unsynced_schema_change(), Ok(true));
}

#[test]
fn required_full_sync_refuses_sync_without_schema_change() {
	let fake = ready();

	fake.require_full_sync();

	assert_eq!(fake.has_unsynced_schema_change(), Ok(false));
	assert!(matches!(fake.sync(), Err(Error::FullSyncNeeded(_))));
	fake.sync_with_upload().unwrap();
	assert_eq!(fake.sync(), Ok(()));
}

#[test]
fn has_unsynced_schema_change_follows_bridge_state() {
	let fake = ready();
	fake.set_bridge_down();
	assert_eq!(fake.has_unsynced_schema_change(), Err(bridge_down()));
}
