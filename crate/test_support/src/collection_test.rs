extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{Collection as _, Error, Model, NewNote, Review, Template};

use crate::collection::FakeCollection;

fn bridge_down() -> Error {
	Error::Bridge(FakeCollection::BRIDGE_DOWN.to_owned())
}

fn template(name: &str) -> Template {
	Template {
		name: name.to_owned(),
		front: String::new(),
		back: String::new(),
	}
}

fn guarded(name: &str, field: &str) -> Template {
	Template {
		front: format!(" {{{{#{field}}}}}{{{{{field}}}}}{{{{/{field}}}}}"),
		..template(name)
	}
}

fn model() -> Model {
	Model {
		name: "Chem".to_owned(),
		field_list: vec!["name".to_owned(), "symbol".to_owned()],
		css: String::new(),
		template_list: vec![
			template("image"),
			template("name"),
			guarded("symbol", "symbol"),
		],
	}
}

fn field(name: &str, symbol: &str) -> BTreeMap<String, String> {
	BTreeMap::from([
		("name".to_owned(), name.to_owned()),
		("symbol".to_owned(), symbol.to_owned()),
	])
}

fn new_note(name: &str, symbol: &str) -> NewNote {
	NewNote {
		deck: "Chem".to_owned(),
		model: "Chem".to_owned(),
		field: field(name, symbol),
		tag_list: vec!["a".to_owned()],
	}
}

fn ready() -> FakeCollection {
	let fake = FakeCollection::new();
	fake.create_deck("Chem").unwrap();
	fake.create_model(&model()).unwrap();
	fake
}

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
fn add_model_field_appends_field_and_fills_existing_notes_empty() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();

	fake.add_model_field("Chem", "name_variant").unwrap();

	assert_eq!(
		fake.model_field_names("Chem").unwrap(),
		["name", "symbol", "name_variant"]
	);
	let info = &fake.notes_info(&[id]).unwrap()[0];
	assert_eq!(info.field["name_variant"], "");
	assert_eq!(info.field["name"], "Water");
}

#[test]
fn add_model_field_duplicate_or_unknown_model_is_error() {
	let fake = ready();
	assert!(matches!(
		fake.add_model_field("Chem", "name"),
		Err(Error::Anki(_))
	));
	assert!(matches!(
		fake.add_model_field("Nope", "name_variant"),
		Err(Error::Anki(_))
	));
	assert_eq!(fake.model_field_names("Chem").unwrap(), ["name", "symbol"]);
}

#[test]
fn add_model_template_appends_template_and_gives_existing_notes_a_card() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	assert_eq!(ord_list(&fake, id), [0, 1, 2]);

	fake.add_model_template("Chem", &template("typed")).unwrap();

	let name_list: Vec<String> = fake
		.model_templates("Chem")
		.unwrap()
		.into_iter()
		.map(|found| found.name)
		.collect();
	assert_eq!(name_list, ["image", "name", "symbol", "typed"]);
	assert_eq!(ord_list(&fake, id), [0, 1, 2, 3]);
}

#[test]
fn add_model_template_duplicate_or_unknown_model_is_error() {
	let fake = ready();
	assert!(matches!(
		fake.add_model_template("Chem", &template("name")),
		Err(Error::Anki(_))
	));
	assert!(matches!(
		fake.add_model_template("Nope", &template("typed")),
		Err(Error::Anki(_))
	));
	assert_eq!(fake.model_templates("Chem").unwrap().len(), 3);
}

#[test]
fn created_deck_takes_notes_and_create_is_idempotent() {
	let fake = FakeCollection::new();
	fake.create_model(&model()).unwrap();
	assert!(matches!(
		fake.add_note(&new_note("Water", "H2O")),
		Err(Error::Anki(_))
	));
	fake.create_deck("Chem").unwrap();
	fake.create_deck("Chem").unwrap();
	let _note = fake.add_note(&new_note("Water", "H2O")).unwrap();
}

#[test]
fn model_templates_and_styling_read_the_stored_model() {
	let fake = ready();
	fake.update_model(&Model {
		css: ".x {}".to_owned(),
		..model()
	})
	.unwrap();

	let template_list = fake.model_templates("Chem").unwrap();

	assert_eq!(template_list, model().template_list);
	assert_eq!(fake.model_styling("Chem").unwrap(), ".x {}");
	assert!(matches!(fake.model_templates("x"), Err(Error::Anki(_))));
	assert!(matches!(fake.model_styling("x"), Err(Error::Anki(_))));
}

#[test]
fn update_model_is_counted() {
	let fake = ready();
	assert_eq!(fake.update_model_count(), 0);

	fake.update_model(&model()).unwrap();

	assert_eq!(fake.update_model_count(), 1);
}

#[test]
fn model_create_lists_names_and_fields() {
	let fake = ready();
	assert_eq!(fake.model_names().unwrap(), ["Chem"]);
	assert_eq!(fake.model_field_names("Chem").unwrap(), ["name", "symbol"]);
}

#[test]
fn model_duplicate_and_unknown_are_errors() {
	let fake = ready();
	assert!(matches!(fake.create_model(&model()), Err(Error::Anki(_))));
	assert!(matches!(fake.model_field_names("x"), Err(Error::Anki(_))));
	let other = Model {
		name: "x".to_owned(),
		..model()
	};
	assert!(matches!(fake.update_model(&other), Err(Error::Anki(_))));
}

#[test]
fn update_model_updates_existing_templates_by_name() {
	let fake = ready();
	let updated = Model {
		css: ".x {}".to_owned(),
		template_list: vec![Template {
			name: "image".to_owned(),
			front: "F".to_owned(),
			back: "B".to_owned(),
		}],
		..model()
	};
	fake.update_model(&updated).unwrap();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	assert_eq!(fake.notes_info(&[id]).unwrap()[0].card_list.len(), 3);
	assert_eq!(
		fake.template_of("Chem", "image"),
		Some(("F".to_owned(), "B".to_owned()))
	);
	assert_eq!(
		fake.template_of("Chem", "name"),
		Some((String::new(), String::new()))
	);
}

#[test]
fn update_model_unknown_template_is_error_and_changes_nothing() {
	let fake = ready();
	let updated = Model {
		css: ".x {}".to_owned(),
		template_list: vec![template("image"), template("extra")],
		..model()
	};
	assert!(matches!(fake.update_model(&updated), Err(Error::Anki(_))));
	assert_eq!(fake.template_of("Chem", "extra"), None);
	assert_eq!(fake.template_of("none", "image"), None);
	assert_eq!(fake.css_of("Chem"), Some(String::new()));
}

#[test]
fn add_note_returns_ids_and_notes_info_reports_them() {
	let fake = ready();
	let first = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let second = fake.add_note(&new_note("Salt", "NaCl")).unwrap();
	assert_ne!(first, second);
	let info = fake.notes_info(&[first]).unwrap();
	assert_eq!(info.len(), 1);
	assert_eq!(info[0].note_id, first);
	assert_eq!(info[0].model_name, "Chem");
	assert_eq!(info[0].tag_list, ["a"]);
	assert_eq!(info[0].field, field("Water", "H2O"));
}

#[test]
fn add_note_unknown_deck_or_model_is_error() {
	let fake = ready();
	let bad_deck = NewNote {
		deck: "x".to_owned(),
		..new_note("a", "b")
	};
	let bad_model = NewNote {
		model: "x".to_owned(),
		..new_note("a", "b")
	};
	assert!(matches!(fake.add_note(&bad_deck), Err(Error::Anki(_))));
	assert!(matches!(fake.add_note(&bad_model), Err(Error::Anki(_))));
}

#[test]
fn notes_info_skips_unknown_ids() {
	let fake = ready();
	assert_eq!(fake.notes_info(&[404]).unwrap(), Vec::new());
}

#[test]
fn symbol_card_only_with_symbol() {
	let fake = ready();
	let with = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let without = fake.add_note(&new_note("Salt", "")).unwrap();
	let with_card = fake.notes_info(&[with]).unwrap()[0].card_list.clone();
	let without_card = fake.notes_info(&[without]).unwrap()[0].card_list.clone();
	let ord_of = |card_list: &[u64]| -> Vec<u32> {
		fake.cards_info(card_list)
			.unwrap()
			.iter()
			.map(|card| card.ord)
			.collect()
	};
	assert_eq!(ord_of(&with_card), [0, 1, 2]);
	assert_eq!(ord_of(&without_card), [0, 1]);
}

#[test]
fn symbol_card_appears_when_symbol_is_filled_later() {
	let fake = ready();
	let id = fake.add_note(&new_note("Salt", "")).unwrap();
	fake.update_note_fields(id, &field("Salt", "NaCl")).unwrap();
	assert_eq!(fake.notes_info(&[id]).unwrap()[0].card_list.len(), 3);
	fake.update_note_fields(id, &field("Salt", "NaCl")).unwrap();
	assert_eq!(fake.notes_info(&[id]).unwrap()[0].card_list.len(), 3);
}

#[test]
fn cards_start_new_and_can_be_set() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let card = fake.notes_info(&[id]).unwrap()[0].card_list[0];
	let before = fake.cards_info(&[card]).unwrap()[0];
	assert_eq!(before.note_id, id);
	assert!(before.new);
	fake.set_card_state(card, false, 21, 2);
	let after = fake.cards_info(&[card]).unwrap()[0];
	assert!(!after.new);
	assert_eq!((after.interval, after.lapses), (21, 2));
	assert_eq!(fake.cards_info(&[404]).unwrap(), Vec::new());
}

#[test]
fn note_write_bumps_modified() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let modified = |collection: &FakeCollection| collection.notes_info(&[id]).unwrap()[0].modified;
	let added = modified(&fake);
	fake.update_note_fields(id, &field("Aqua", "H2O")).unwrap();
	let updated = modified(&fake);
	fake.add_tags(&[id], "b").unwrap();
	let tagged = modified(&fake);
	fake.remove_tags(&[id], "b").unwrap();
	let untagged = modified(&fake);
	assert!(added < updated && updated < tagged && tagged < untagged);
}

#[test]
fn tags_add_without_duplicate_and_remove() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	fake.add_tags(&[id, 404], "b").unwrap();
	fake.add_tags(&[id], "b").unwrap();
	assert_eq!(fake.notes_info(&[id]).unwrap()[0].tag_list, ["a", "b"]);
	fake.remove_tags(&[id, 404], "a").unwrap();
	assert_eq!(fake.notes_info(&[id]).unwrap()[0].tag_list, ["b"]);
}

#[test]
fn update_fields_unknown_note_is_error() {
	let fake = ready();
	assert!(matches!(
		fake.update_note_fields(404, &field("a", "b")),
		Err(Error::Anki(_))
	));
}

#[test]
fn find_notes_filters_by_deck_note_and_tag() {
	let fake = ready();
	fake.create_deck("Other").unwrap();
	let in_chem = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let in_other = fake
		.add_note(&NewNote {
			deck: "Other".to_owned(),
			..new_note("Salt", "NaCl")
		})
		.unwrap();
	fake.add_tags(&[in_other], "b").unwrap();
	assert_eq!(fake.find_notes("").unwrap(), [in_chem, in_other]);
	assert_eq!(fake.find_notes("deck:Chem").unwrap(), [in_chem]);
	assert_eq!(fake.find_notes("note:Chem tag:b").unwrap(), [in_other]);
	assert_eq!(fake.find_notes("note:x").unwrap(), Vec::<u64>::new());
	assert!(matches!(fake.find_notes("front:x"), Err(Error::Anki(_))));
}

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

#[test]
fn reviews_are_seeded_and_default_empty() {
	let fake = FakeCollection::new();
	let review = Review {
		ease: 3,
		time_ms: 5,
		interval: 3,
	};
	fake.seed_reviews(1, vec![review]);
	let result = fake.reviews_of_cards(&[1, 2]).unwrap();
	assert_eq!(result[&1], [review]);
	assert_eq!(result[&2], Vec::new());
}

#[test]
fn new_position_is_recorded() {
	let fake = FakeCollection::new();
	assert_eq!(fake.position(3), None);
	fake.set_new_position(3, 9).unwrap();
	assert_eq!(fake.position(3), Some(9));
}

#[test]
fn new_position_sets_card_due() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let card = fake.notes_info(&[id]).unwrap()[0].card_list[0];
	assert_ne!(fake.cards_info(&[card]).unwrap()[0].due, 9);

	fake.set_new_position(card, 9).unwrap();

	assert_eq!(fake.cards_info(&[card]).unwrap()[0].due, 9);
}

#[test]
fn bridge_down_fails_every_call() {
	let fake = ready();
	fake.set_bridge_down();
	let empty = BTreeMap::new();
	assert_eq!(fake.add_model_field("m", "f"), Err(bridge_down()));
	assert_eq!(
		fake.add_model_template("m", &template("t")),
		Err(bridge_down())
	);
	assert_eq!(fake.add_note(&new_note("a", "b")), Err(bridge_down()));
	assert_eq!(fake.add_tags(&[1], "t"), Err(bridge_down()));
	assert_eq!(fake.cards_info(&[1]), Err(bridge_down()));
	assert_eq!(fake.create_deck("d"), Err(bridge_down()));
	assert_eq!(fake.create_model(&model()), Err(bridge_down()));
	assert_eq!(fake.model_styling("m"), Err(bridge_down()));
	assert_eq!(fake.model_templates("m"), Err(bridge_down()));
	assert_eq!(fake.find_notes(""), Err(bridge_down()));
	assert_eq!(fake.model_field_names("m"), Err(bridge_down()));
	assert_eq!(fake.model_names(), Err(bridge_down()));
	assert_eq!(fake.notes_info(&[1]), Err(bridge_down()));
	assert_eq!(fake.remove_tags(&[1], "t"), Err(bridge_down()));
	assert_eq!(fake.retrieve_media_file("m"), Err(bridge_down()));
	assert_eq!(fake.reviews_of_cards(&[1]), Err(bridge_down()));
	assert_eq!(fake.set_new_position(1, 1), Err(bridge_down()));
	assert_eq!(fake.store_media_file("m", b""), Err(bridge_down()));
	assert_eq!(fake.sync(), Err(bridge_down()));
	assert_eq!(fake.sync_with_upload(), Err(bridge_down()));
	assert_eq!(fake.update_model(&model()), Err(bridge_down()));
	assert_eq!(fake.update_note_fields(1, &empty), Err(bridge_down()));
}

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

#[test]
fn set_card_state_ignores_unknown_card() {
	let fake = FakeCollection::new();
	fake.set_card_state(404, false, 1, 1);
	assert_eq!(fake.cards_info(&[404]).unwrap(), Vec::new());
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

fn ord_list(fake: &FakeCollection, note: u64) -> Vec<u32> {
	let card_list = fake.notes_info(&[note]).unwrap()[0].card_list.clone();
	fake.cards_info(&card_list)
		.unwrap()
		.iter()
		.map(|card| card.ord)
		.collect()
}

#[test]
fn guarded_card_in_the_middle_follows_its_field() {
	let fake = FakeCollection::new();
	fake.create_deck("Chem").unwrap();
	fake.create_model(&Model {
		template_list: vec![
			template("name"),
			guarded("symbol", "symbol"),
			template("last"),
		],
		..model()
	})
	.unwrap();
	let id = fake.add_note(&new_note("Salt", "")).unwrap();
	assert_eq!(ord_list(&fake, id), [0, 2]);

	fake.update_note_fields(id, &field("Salt", "NaCl")).unwrap();

	assert_eq!(ord_list(&fake, id), [0, 2, 1]);
}

#[test]
fn emptied_field_keeps_card_until_empty_cards() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let other = fake.add_note(&new_note("Salt", "NaCl")).unwrap();
	fake.update_note_fields(id, &field("Water", "")).unwrap();
	assert_eq!(ord_list(&fake, id), [0, 1, 2]);
	let symbol_card = fake.notes_info(&[id]).unwrap()[0].card_list[2];

	fake.empty_cards();

	assert_eq!(ord_list(&fake, id), [0, 1]);
	assert_eq!(ord_list(&fake, other), [0, 1, 2]);
	assert_eq!(fake.cards_info(&[symbol_card]).unwrap(), Vec::new());
}

#[test]
fn unfinished_guard_requires_nothing() {
	let fake = FakeCollection::new();
	fake.create_deck("Chem").unwrap();
	fake.create_model(&Model {
		template_list: vec![Template {
			front: "{{#symbol".to_owned(),
			..template("open")
		}],
		..model()
	})
	.unwrap();

	let id = fake.add_note(&new_note("Salt", "")).unwrap();

	assert_eq!(ord_list(&fake, id), [0]);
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
