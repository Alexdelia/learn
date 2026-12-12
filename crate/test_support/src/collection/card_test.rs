use anki::{Collection as _, Flag, Model, Template};

use crate::collection::FakeCollection;
use crate::collection::test_support::{field, guarded, model, new_note, ord_list, ready, template};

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
fn set_card_state_ignores_unknown_card() {
	let fake = FakeCollection::new();
	fake.set_card_state(404, false, 1, 1);
	assert_eq!(fake.cards_info(&[404]).unwrap(), Vec::new());
}

#[test]
fn set_card_flag_reads_back() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let card = fake.notes_info(&[id]).unwrap()[0].card_list[0];
	assert_eq!(fake.flag_of(card), None);

	fake.set_card_flag(card, Some(Flag::Green)).unwrap();

	assert_eq!(fake.cards_info(&[card]).unwrap()[0].flag, Some(Flag::Green));
	assert_eq!(fake.flag_of(card), Some(Flag::Green));

	fake.set_card_flag(card, None).unwrap();

	assert_eq!(fake.flag_of(card), None);
}

#[test]
fn flag_card_sets_flag_without_a_bridge_call() {
	let fake = ready();
	let id = fake.add_note(&new_note("Water", "H2O")).unwrap();
	let card = fake.notes_info(&[id]).unwrap()[0].card_list[0];
	fake.fail_call("set_card_flag", 0);

	fake.flag_card(card, Some(Flag::Pink));

	assert_eq!(fake.flag_of(card), Some(Flag::Pink));
	assert_eq!(fake.cards_info(&[card]).unwrap()[0].flag, Some(Flag::Pink));
}

#[test]
fn flag_of_unknown_card_is_none() {
	let fake = FakeCollection::new();
	fake.flag_card(404, Some(Flag::Red));
	assert_eq!(fake.flag_of(404), None);
	fake.set_card_flag(404, Some(Flag::Red)).unwrap();
	assert_eq!(fake.flag_of(404), None);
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
