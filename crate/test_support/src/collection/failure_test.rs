extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Collection as _, Error, SettingMap};

use crate::collection::test_support::{bridge_down, model, new_note, ready, template};

#[test]
fn bridge_down_fails_every_note_and_card_call() {
	let fake = ready();
	fake.set_bridge_down();
	let empty = BTreeMap::new();
	assert_eq!(fake.add_note(&new_note("a", "b")), Err(bridge_down()));
	assert_eq!(fake.add_tags(&[1], "t"), Err(bridge_down()));
	assert_eq!(fake.cards_info(&[1]), Err(bridge_down()));
	assert_eq!(fake.delete_notes(&[1]), Err(bridge_down()));
	assert_eq!(fake.find_notes(""), Err(bridge_down()));
	assert_eq!(fake.notes_info(&[1]), Err(bridge_down()));
	assert_eq!(fake.remove_tags(&[1], "t"), Err(bridge_down()));
	assert_eq!(fake.reviews_of_cards(&[1]), Err(bridge_down()));
	assert_eq!(fake.set_card_flag(1, None), Err(bridge_down()));
	assert_eq!(fake.set_new_position(1, 1), Err(bridge_down()));
	assert_eq!(fake.update_note_fields(1, &empty), Err(bridge_down()));
}

#[test]
fn bridge_down_fails_every_model_deck_and_setting_call() {
	let fake = ready();
	fake.set_bridge_down();
	assert_eq!(fake.add_model_field("m", "f"), Err(bridge_down()));
	assert_eq!(
		fake.add_model_template("m", &template("t")),
		Err(bridge_down())
	);
	assert_eq!(fake.create_deck("d"), Err(bridge_down()));
	assert_eq!(fake.create_model(&model()), Err(bridge_down()));
	assert_eq!(fake.model_styling("m"), Err(bridge_down()));
	assert_eq!(fake.model_templates("m"), Err(bridge_down()));
	assert_eq!(fake.model_field_names("m"), Err(bridge_down()));
	assert_eq!(fake.model_names(), Err(bridge_down()));
	assert_eq!(fake.retrieve_media_file("m"), Err(bridge_down()));
	assert_eq!(
		fake.set_settings(&[], &SettingMap::new()),
		Err(bridge_down())
	);
	assert_eq!(fake.settings(&[]), Err(bridge_down()));
	assert_eq!(fake.store_media_file("m", b""), Err(bridge_down()));
	assert_eq!(fake.sync(), Err(bridge_down()));
	assert_eq!(fake.sync_with_upload(), Err(bridge_down()));
	assert_eq!(fake.update_model(&model()), Err(bridge_down()));
}

#[test]
fn fail_call_fails_the_named_action_after_skipped_calls() {
	let collection = ready();
	collection.fail_call("sync", 1);

	assert_eq!(collection.sync(), Ok(()));
	assert_eq!(
		collection.sync(),
		Err(Error::Anki(
			"fake collection: forced failure of sync".to_owned()
		))
	);
	assert_eq!(collection.model_names().unwrap().len(), 1);
	assert_eq!(collection.sync_count(), 1);
}

#[test]
fn bridge_down_after_fails_every_later_call_until_up() {
	let fake = ready();
	fake.bridge_down_after("sync", 1);

	assert_eq!(fake.sync(), Ok(()));
	assert_eq!(fake.model_names().unwrap(), ["Chem"]);
	assert_eq!(fake.sync(), Ok(()));
	assert_eq!(fake.model_names(), Err(bridge_down()));
	assert_eq!(fake.sync(), Err(bridge_down()));
	fake.set_bridge_up();
	assert_eq!(fake.sync(), Ok(()));
	assert_eq!(fake.sync_count(), 3);
}
