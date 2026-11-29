use std::fs;
use std::path::Path;

use anki::{Collection as _, Model};
use item::Store;
use test_support::FakeCollection;

use crate::error::Error;
use crate::model::{MODEL_NAME, ensure_model, load_model};
use crate::note::FIELD_LIST;

fn committed() -> Store {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../chemistry");
	Store::new(root)
}

fn temp_store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let card = directory.path().join("card");
	fs::create_dir_all(&card).unwrap();
	for name in ["image", "name", "symbol"] {
		for side in ["front", "back"] {
			fs::write(
				card.join(format!("{name}_{side}.html")),
				format!("{name} {side}"),
			)
			.unwrap();
		}
	}
	fs::write(card.join("style.css"), "css").unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn committed_model() -> Model {
	load_model(&committed()).unwrap()
}

#[test]
fn creates_missing_model() {
	let collection = FakeCollection::new();
	let model = committed_model();

	ensure_model(&collection, &model).unwrap();

	assert_eq!(collection.model_names().unwrap(), [MODEL_NAME]);
	assert_eq!(
		collection.model_field_names(MODEL_NAME).unwrap(),
		FIELD_LIST
	);
}

#[test]
fn updates_existing_model() {
	let collection = FakeCollection::new();
	let (_directory, store) = temp_store();
	let old = committed_model();
	ensure_model(&collection, &old).unwrap();

	ensure_model(&collection, &load_model(&store).unwrap()).unwrap();

	assert_eq!(collection.css_of(MODEL_NAME).unwrap(), "css");
	assert_eq!(
		collection.template_of(MODEL_NAME, "name").unwrap(),
		("name front".to_owned(), "name back".to_owned())
	);
}

#[test]
fn field_mismatch_is_error() {
	let collection = FakeCollection::new();
	let mut stale = committed_model();
	stale.field_list.truncate(1);
	collection.create_model(&stale).unwrap();

	let error = ensure_model(&collection, &committed_model()).unwrap_err();

	assert_eq!(
		error,
		Error::FieldMismatch {
			expected: committed_model().field_list,
			found: vec!["id".to_owned()],
		}
	);
}

#[test]
fn unreachable_anki_is_error() {
	let collection = FakeCollection::new();
	collection.set_unreachable();

	let error = ensure_model(&collection, &committed_model()).unwrap_err();

	assert_eq!(error, Error::Anki(anki::Error::Unreachable));
}

#[test]
fn committed_templates_load() {
	let model = committed_model();
	let name_list: Vec<&str> = model
		.template_list
		.iter()
		.map(|template| template.name.as_str())
		.collect();

	assert_eq!(name_list, ["image", "name", "symbol"]);
	assert_eq!(model.name, MODEL_NAME);
	assert_ne!(model.css, "");
	for template in &model.template_list {
		assert_ne!(template.front, "");
		assert!(template.back.contains("{{kind}}") && template.back.contains("{{rank}}"));
	}
	for field in FIELD_LIST {
		let plain = format!("{{{{{field}}}}}");
		let block = format!("{{{{#{field}}}}}");
		assert!(
			model.template_list.iter().any(|template| {
				[&template.front, &template.back]
					.iter()
					.any(|side| side.contains(&plain) || side.contains(&block))
			}) || field == "id",
			"{field}"
		);
	}
}

#[test]
fn symbol_front_is_conditional() {
	let model = committed_model();
	let front = model.template_list.last().unwrap().front.trim().to_owned();

	assert!(front.starts_with("{{#symbol}}"));
	assert!(front.ends_with("{{/symbol}}"));
}

#[test]
fn missing_card_file_is_error() {
	let (directory, store) = temp_store();
	fs::remove_file(directory.path().join("card/style.css")).unwrap();

	assert_eq!(
		load_model(&store).unwrap_err(),
		Error::MissingFile("card/style.css".to_owned())
	);
}

#[test]
fn unreadable_card_file_is_store_error() {
	let (directory, store) = temp_store();
	let path = directory.path().join("card/style.css");
	fs::remove_file(&path).unwrap();
	fs::create_dir_all(&path).unwrap();

	assert!(matches!(load_model(&store).unwrap_err(), Error::Store(_)));
}

#[test]
fn missing_template_file_is_error() {
	let (directory, store) = temp_store();
	fs::remove_file(directory.path().join("card/name_back.html")).unwrap();

	assert_eq!(
		load_model(&store).unwrap_err(),
		Error::MissingFile("card/name_back.html".to_owned())
	);
}

#[test]
fn template_name_mismatch_is_error() {
	let collection = FakeCollection::new();
	let mut stale = committed_model();
	stale.template_list.truncate(1);
	collection.create_model(&stale).unwrap();

	let error = ensure_model(&collection, &committed_model()).unwrap_err();

	assert_eq!(
		error,
		Error::TemplateMismatch {
			expected: vec!["image".to_owned(), "name".to_owned(), "symbol".to_owned()],
			found: vec!["image".to_owned()],
		}
	);
	assert_eq!(collection.update_model_count(), 0);
}

#[test]
fn same_model_is_not_updated() {
	let collection = FakeCollection::new();
	ensure_model(&collection, &committed_model()).unwrap();

	ensure_model(&collection, &committed_model()).unwrap();

	assert_eq!(collection.update_model_count(), 0);
}

#[test]
fn changed_template_updates_model() {
	let collection = FakeCollection::new();
	ensure_model(&collection, &committed_model()).unwrap();
	let mut changed = committed_model();
	changed.template_list[2].back.push_str("<hr>");

	ensure_model(&collection, &changed).unwrap();

	assert_eq!(collection.update_model_count(), 1);
	assert!(
		collection
			.template_of(MODEL_NAME, "symbol")
			.unwrap()
			.1
			.ends_with("<hr>")
	);
}

#[test]
fn template_or_styling_read_failure_is_error() {
	for action in ["model_templates", "model_styling"] {
		let collection = FakeCollection::new();
		ensure_model(&collection, &committed_model()).unwrap();
		collection.fail_call(action, 0);

		let error = ensure_model(&collection, &committed_model()).unwrap_err();

		assert!(matches!(error, Error::Anki(_)), "{action}");
	}
}

#[test]
fn update_failure_is_error() {
	let collection = FakeCollection::new();
	ensure_model(&collection, &committed_model()).unwrap();
	collection.fail_call("update_model", 0);
	let mut changed = committed_model();
	changed.css.push_str(".x {}");

	let error = ensure_model(&collection, &changed).unwrap_err();

	assert!(matches!(error, Error::Anki(_)));
}

#[test]
fn missing_front_file_is_error() {
	let (directory, store) = temp_store();
	fs::remove_file(directory.path().join("card/name_front.html")).unwrap();

	assert_eq!(
		load_model(&store).unwrap_err(),
		Error::MissingFile("card/name_front.html".to_owned())
	);
}

#[test]
fn field_order_matches_note_type_definition() {
	assert_eq!(
		committed_model().field_list,
		[
			"id",
			"kind",
			"name",
			"symbol",
			"number",
			"composition",
			"hook",
			"name_origin",
			"discovery_who",
			"discovery_when",
			"discovery_where",
			"found_in",
			"uses",
			"radioactive",
			"known_for",
			"image",
			"caption",
			"rank"
		]
	);
}

#[test]
fn name_back_shows_caption_and_radioactive_label_only() {
	let model = committed_model();
	let back = &model.template_list[1].back;

	assert!(back.contains("{{#caption}}"));
	assert!(!back.contains("{{radioactive}}"));
	assert!(back.contains("{{#radioactive}}"));
}

#[test]
fn invalid_utf8_card_file_is_error() {
	let (directory, store) = temp_store();
	fs::write(directory.path().join("card/style.css"), [0xff_u8, 0xfe]).unwrap();

	let error = load_model(&store).unwrap_err();

	assert_eq!(
		error,
		Error::Store(item::Error::Decode {
			path: directory.path().join("card/style.css")
		})
	);
}

#[test]
fn rank_dash_only_with_rank() {
	for template in &committed_model().template_list {
		let back = &template.back;

		assert!(
			back.contains("{{kind}}{{#rank}} - {{rank}}{{/rank}}"),
			"{}",
			template.name
		);
		assert!(!back.contains("{{kind}} - {{rank}}"), "{}", template.name);
	}
}
