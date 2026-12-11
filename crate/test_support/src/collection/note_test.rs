use anki::{Collection as _, Error, NewNote};

use crate::collection::FakeCollection;
use crate::collection::test_support::{field, model, new_note, ready};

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
fn find_notes_accepts_quoted_deck() {
	let fake = ready();
	let in_chem = fake.add_note(&new_note("Water", "H2O")).unwrap();
	assert_eq!(fake.find_notes("deck:\"Chem\" tag:a").unwrap(), [in_chem]);
}

#[test]
fn delete_note_removes_note_and_its_cards() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let card_list = fake.notes_info(&[id]).unwrap()[0].card_list.clone();

	fake.delete_note(id);

	assert_eq!(fake.notes_info(&[id]).unwrap(), Vec::new());
	assert_eq!(fake.cards_info(&card_list).unwrap(), Vec::new());
	assert_eq!(fake.find_notes("deck:Chem").unwrap(), Vec::<u64>::new());
}

#[test]
fn delete_notes_removes_notes_and_their_cards() {
	let fake = ready();
	let gone = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let kept = fake.add_note(&new_note("Salt", "NaCl")).unwrap();
	let gone_card_list = fake.notes_info(&[gone]).unwrap()[0].card_list.clone();
	let kept_card_list = fake.notes_info(&[kept]).unwrap()[0].card_list.clone();

	fake.delete_notes(&[gone]).unwrap();

	assert_eq!(fake.notes_info(&[gone]).unwrap(), Vec::new());
	assert_eq!(fake.cards_info(&gone_card_list).unwrap(), Vec::new());
	assert_eq!(fake.find_notes("").unwrap(), [kept]);
	assert_eq!(
		fake.cards_info(&kept_card_list).unwrap().len(),
		kept_card_list.len()
	);
}

#[test]
fn delete_notes_ignores_unknown_id() {
	let fake = ready();
	let kept = fake.add_note(&new_note("Salt", "NaCl")).unwrap();

	fake.delete_notes(&[404]).unwrap();

	assert_eq!(fake.find_notes("").unwrap(), [kept]);
}

#[test]
fn delete_notes_forgets_new_position_of_their_cards() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let card = fake.notes_info(&[id]).unwrap()[0].card_list[0];
	fake.set_new_position(card, 9).unwrap();
	assert_eq!(fake.position(card), Some(9));

	fake.delete_notes(&[id]).unwrap();

	assert_eq!(fake.position(card), None);
}
