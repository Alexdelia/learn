extern crate alloc;

use alloc::collections::BTreeMap;
use std::path::Path;

use anki::{Collection as _, Model, NewNote, Review};
use chemistry::Chemistry;
use store::Store;
use subject::Subject as _;
use test_support::FakeCollection;

use crate::error::Error;
use crate::model::{ModelChange, ensure_model};

const MODEL_NAME: &str = "learn-chemistry";

fn committed() -> Store {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../chemistry");
	Store::new(root)
}

fn committed_model() -> Model {
	Chemistry.model(&committed()).unwrap()
}

fn ensure_ok(collection: &FakeCollection, model: &Model) {
	assert_eq!(ensure_model(collection, model).map(|_change| ()), Ok(()));
}

#[test]
fn creates_missing_model() {
	let collection = FakeCollection::new();
	let model = committed_model();

	ensure_ok(&collection, &model);

	assert_eq!(collection.model_names().unwrap(), [MODEL_NAME]);
	assert_eq!(
		collection.model_field_names(MODEL_NAME).unwrap(),
		committed_model().field_list
	);
}

#[test]
fn updates_existing_model() {
	let collection = FakeCollection::new();
	let old = committed_model();
	ensure_ok(&collection, &old);
	let mut changed = old;
	changed.css = "css\nhead".to_owned();
	changed.template_list[0].front = "fact front".to_owned();
	changed.template_list[0].back = "fact back".to_owned();

	ensure_ok(&collection, &changed);

	assert_eq!(collection.css_of(MODEL_NAME).unwrap(), "css\nhead");
	assert_eq!(
		collection.template_of(MODEL_NAME, "fact").unwrap(),
		("fact front".to_owned(), "fact back".to_owned())
	);
}

#[test]
fn field_mismatch_is_error() {
	let collection = FakeCollection::new();
	let mut stale = committed_model();
	stale.field_list.swap(0, 1);
	collection.create_model(&stale).unwrap();

	let error = ensure_model(&collection, &committed_model()).unwrap_err();

	assert_eq!(
		error,
		Error::FieldMismatch {
			expected: committed_model().field_list,
			found: stale.field_list,
		}
	);
}

#[test]
fn bridge_down_is_error() {
	let collection = FakeCollection::new();
	collection.set_bridge_down();

	let error = ensure_model(&collection, &committed_model()).unwrap_err();

	assert_eq!(
		error,
		Error::Anki(anki::Error::Bridge(FakeCollection::BRIDGE_DOWN.to_owned()))
	);
}

#[test]
fn template_name_mismatch_is_error() {
	let collection = FakeCollection::new();
	let mut stale = committed_model();
	stale.template_list.truncate(1);
	stale.template_list[0].name = "other".to_owned();
	collection.create_model(&stale).unwrap();

	let error = ensure_model(&collection, &committed_model()).unwrap_err();

	assert_eq!(
		error,
		Error::TemplateMismatch {
			expected: Chemistry
				.card_list()
				.iter()
				.map(|name| (*name).to_owned())
				.collect(),
			found: vec!["other".to_owned()],
		}
	);
	assert_eq!(collection.update_model_count(), 0);
}

#[test]
fn same_model_is_not_updated() {
	let collection = FakeCollection::new();
	ensure_ok(&collection, &committed_model());

	ensure_ok(&collection, &committed_model());

	assert_eq!(collection.update_model_count(), 0);
}

#[test]
fn changed_template_updates_model() {
	let collection = FakeCollection::new();
	ensure_ok(&collection, &committed_model());
	let mut changed = committed_model();
	changed
		.template_list
		.last_mut()
		.unwrap()
		.back
		.push_str("<hr>");

	ensure_ok(&collection, &changed);

	assert_eq!(collection.update_model_count(), 1);
	assert!(
		collection
			.template_of(MODEL_NAME, "number")
			.unwrap()
			.1
			.ends_with("<hr>")
	);
}

#[test]
fn template_or_styling_read_failure_is_error() {
	for action in ["model_templates", "model_styling"] {
		let collection = FakeCollection::new();
		ensure_ok(&collection, &committed_model());
		collection.fail_call(action, 0);

		let error = ensure_model(&collection, &committed_model()).unwrap_err();

		assert!(matches!(error, Error::Anki(_)), "{action}");
	}
}

#[test]
fn update_failure_is_error() {
	let collection = FakeCollection::new();
	ensure_ok(&collection, &committed_model());
	collection.fail_call("update_model", 0);
	let mut changed = committed_model();
	changed.css.push_str(".x {}");

	let error = ensure_model(&collection, &changed).unwrap_err();

	assert!(matches!(error, Error::Anki(_)));
}

fn seed_note(collection: &FakeCollection, id: &str) -> u64 {
	collection.create_deck("learn::chemistry").unwrap();
	collection
		.add_note(&NewNote {
			deck: "learn::chemistry".to_owned(),
			field: BTreeMap::from([("id".to_owned(), id.to_owned())]),
			model: MODEL_NAME.to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap()
}

#[test]
fn appended_field_added_in_place() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	drop(stale.field_list.pop());
	collection.create_model(&stale).unwrap();
	let note = seed_note(&collection, "iron");

	let change = ensure_model(&collection, &model).unwrap();

	assert_eq!(change, ModelChange::Appended);
	assert_eq!(
		collection.model_field_names(MODEL_NAME).unwrap(),
		model.field_list
	);
	let found = collection.notes_info(&[note]).unwrap();
	assert_eq!(found.len(), 1);
	assert_eq!(found[0].field["id"], "iron");
}

#[test]
fn appended_template_added_in_place() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	drop(stale.template_list.pop());
	collection.create_model(&stale).unwrap();

	let change = ensure_model(&collection, &model).unwrap();

	assert_eq!(change, ModelChange::Appended);
	assert_eq!(
		collection.model_templates(MODEL_NAME).unwrap(),
		model.template_list
	);
}

#[test]
fn appended_tail_of_several_keeps_order() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	stale.field_list.truncate(30);
	stale.template_list.truncate(3);
	collection.create_model(&stale).unwrap();

	ensure_ok(&collection, &model);

	assert_eq!(
		collection.model_field_names(MODEL_NAME).unwrap(),
		model.field_list
	);
	assert_eq!(
		collection.model_templates(MODEL_NAME).unwrap(),
		model.template_list
	);
}

#[test]
fn append_also_updates_styling_and_old_templates() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	drop(stale.template_list.pop());
	stale.css = "old css".to_owned();
	stale.template_list[0].front = "old front".to_owned();
	collection.create_model(&stale).unwrap();

	ensure_ok(&collection, &model);

	assert_eq!(collection.css_of(MODEL_NAME).unwrap(), model.css);
	assert_eq!(
		collection.model_templates(MODEL_NAME).unwrap(),
		model.template_list
	);
}

#[test]
fn reordered_field_still_mismatch() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	drop(stale.field_list.pop());
	stale.field_list.swap(0, 1);
	collection.create_model(&stale).unwrap();

	let error = ensure_model(&collection, &model).unwrap_err();

	assert!(error.to_string().starts_with("note type fields differ"));
	assert_eq!(collection.model_field_names(MODEL_NAME).unwrap().len(), 34);
}

#[test]
fn removed_template_still_mismatch() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	drop(stale.template_list.remove(0));
	collection.create_model(&stale).unwrap();

	let error = ensure_model(&collection, &model).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("note type card templates differ")
	);
	assert_eq!(collection.model_templates(MODEL_NAME).unwrap().len(), 10);
}

#[test]
fn field_append_with_template_mismatch_changes_nothing() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	drop(stale.field_list.pop());
	drop(stale.template_list.remove(0));
	collection.create_model(&stale).unwrap();

	let error = ensure_model(&collection, &model).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("note type card templates differ")
	);
	assert_eq!(collection.model_field_names(MODEL_NAME).unwrap().len(), 34);
}

#[test]
fn append_failure_is_error() {
	for action in ["add_model_field", "add_model_template", "update_model"] {
		let collection = FakeCollection::new();
		let model = committed_model();
		let mut stale = model.clone();
		drop(stale.field_list.pop());
		drop(stale.template_list.pop());
		stale.css = "old".to_owned();
		collection.create_model(&stale).unwrap();
		collection.fail_call(action, 0);

		let error = ensure_model(&collection, &model).unwrap_err();

		assert!(matches!(error, Error::Anki(_)), "{action}");
	}
}

#[test]
fn change_kind_follows_what_was_done() {
	let collection = FakeCollection::new();
	let model = committed_model();

	assert_eq!(
		ensure_model(&collection, &model).unwrap(),
		ModelChange::Created
	);
	assert_eq!(
		ensure_model(&collection, &model).unwrap(),
		ModelChange::Same
	);
	let mut changed = model;
	changed.css.push_str(".x {}");
	assert_eq!(
		ensure_model(&collection, &changed).unwrap(),
		ModelChange::Updated
	);
}

#[test]
fn reordered_templates_stay_same() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	stale.template_list.reverse();
	collection.create_model(&stale).unwrap();

	assert_eq!(ensure_model(&collection, &model), Ok(ModelChange::Same));
	assert_eq!(collection.update_model_count(), 0);
}

#[test]
fn fresh_model_is_created() {
	let collection = FakeCollection::new();

	assert_eq!(
		ensure_model(&collection, &committed_model()),
		Ok(ModelChange::Created)
	);
}

#[test]
fn number_template_appended_in_place() {
	let collection = FakeCollection::new();
	let model = committed_model();
	let mut stale = model.clone();
	let appended = stale.template_list.pop().unwrap();
	assert_eq!(appended.name, "number");
	collection.create_model(&stale).unwrap();
	collection.create_deck("learn::chemistry").unwrap();
	let element = collection
		.add_note(&NewNote {
			deck: "learn::chemistry".to_owned(),
			field: BTreeMap::from([
				("id".to_owned(), "iron".to_owned()),
				("number".to_owned(), "26".to_owned()),
			]),
			model: MODEL_NAME.to_owned(),
			tag_list: Vec::new(),
		})
		.unwrap();
	let numberless = seed_note(&collection, "unobtainium");
	let reviewed = collection.notes_info(&[element]).unwrap()[0].card_list[0];
	let review = Review {
		ease: 3,
		interval: 3,
		time_ms: 1_795_908_600_000,
	};
	collection.seed_reviews(reviewed, vec![review]);
	let card_count = |note: u64| collection.notes_info(&[note]).unwrap()[0].card_list.len();
	let element_before = card_count(element);
	let numberless_before = card_count(numberless);

	assert_eq!(ensure_model(&collection, &model), Ok(ModelChange::Appended));

	assert_eq!(
		collection.model_templates(MODEL_NAME).unwrap(),
		model.template_list
	);
	assert_eq!(card_count(element), element_before + 1);
	assert_eq!(card_count(numberless), numberless_before);
	assert_eq!(
		collection.reviews_of_cards(&[reviewed]).unwrap()[&reviewed],
		[review]
	);
}
