use std::fs;
use std::path::Path;

use anki::{Collection as _, Model};
use item::{SLOT_LIST, Store};
use test_support::FakeCollection;

use crate::error::Error;
use crate::model::{CARD_LIST, MODEL_NAME, ensure_model, load_model};
use crate::note::FIELD_LIST;

fn committed() -> Store {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../chemistry");
	Store::new(root)
}

fn temp_store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let card = directory.path().join("card");
	fs::create_dir_all(&card).unwrap();
	for name in ["fact", "picture", "table", "symbol"] {
		for side in ["front", "back"] {
			fs::write(
				card.join(format!("{name}_{side}.html")),
				format!("{name} @slot@ {side}"),
			)
			.unwrap();
		}
	}
	fs::write(card.join("style.css"), "css").unwrap();
	fs::write(card.join("head.css"), "head").unwrap();
	fs::write(card.join("table.css"), "table").unwrap();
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

	assert_eq!(collection.css_of(MODEL_NAME).unwrap(), "css\nhead\ntable");
	assert_eq!(
		collection.template_of(MODEL_NAME, "fact").unwrap(),
		(
			"fact @slot@ front".to_owned(),
			"fact @slot@ back".to_owned()
		)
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

	assert_eq!(
		error,
		Error::Anki(anki::Error::Bridge(FakeCollection::BRIDGE_DOWN.to_owned()))
	);
}

#[test]
fn committed_templates_load() {
	let model = committed_model();

	assert_eq!(model.name, MODEL_NAME);
	assert_ne!(model.css, "");
	for template in &model.template_list {
		assert_ne!(template.front, "");
		assert!(template.back.contains("{{kind}}") && template.back.contains("{{rank}}"));
	}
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
	fs::remove_file(directory.path().join("card/fact_back.html")).unwrap();

	assert_eq!(
		load_model(&store).unwrap_err(),
		Error::MissingFile("card/fact_back.html".to_owned())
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
			expected: CARD_LIST.iter().map(|name| (*name).to_owned()).collect(),
			found: vec!["fact".to_owned()],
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
	changed
		.template_list
		.last_mut()
		.unwrap()
		.back
		.push_str("<hr>");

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
	fs::remove_file(directory.path().join("card/fact_front.html")).unwrap();

	assert_eq!(
		load_model(&store).unwrap_err(),
		Error::MissingFile("card/fact_front.html".to_owned())
	);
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

fn token_name_list(text: &str) -> Vec<String> {
	text.split("{{")
		.skip(1)
		.filter_map(|part| part.split_once("}}"))
		.map(|(token, _)| token.trim_start_matches(['#', '^', '/']).to_owned())
		.collect()
}

fn real_token_name_list() -> Vec<String> {
	committed_model()
		.template_list
		.iter()
		.flat_map(|template| [template.front.clone(), template.back.clone()])
		.flat_map(|text| token_name_list(&text))
		.collect()
}

fn real_template(name: &str) -> anki::Template {
	committed_model()
		.template_list
		.into_iter()
		.find(|template| template.name == name)
		.unwrap()
}

#[test]
fn card_list_order() {
	assert_eq!(
		CARD_LIST,
		[
			"fact",
			"picture_1",
			"picture_2",
			"picture_3",
			"picture_4",
			"picture_5",
			"picture_6",
			"table",
			"symbol"
		]
	);
	let (_directory, store) = temp_store();
	let name_list: Vec<String> = load_model(&store)
		.unwrap()
		.template_list
		.into_iter()
		.map(|template| template.name)
		.collect();
	assert_eq!(name_list, CARD_LIST);
}

#[test]
fn picture_templates_from_one_file() {
	let (_directory, store) = temp_store();
	let model = load_model(&store).unwrap();

	let picture = &model.template_list[4];

	assert_eq!(picture.name, "picture_4");
	assert_eq!(picture.front, "picture 4 front");
	assert_eq!(picture.back, "picture 4 back");
	assert_eq!(model.template_list[0].front, "fact @slot@ front");
}

#[test]
fn css_joins_files() {
	let (_directory, store) = temp_store();

	assert_eq!(load_model(&store).unwrap().css, "css\nhead\ntable");
}

#[test]
fn missing_include_in_template_is_error() {
	let (directory, store) = temp_store();
	fs::write(directory.path().join("card/symbol_back.html"), "@absent@\n").unwrap();

	assert_eq!(
		load_model(&store).unwrap_err(),
		Error::MissingFile("card/absent.html".to_owned())
	);
}

#[test]
fn real_card_files_reference_known_fields() {
	for name in real_token_name_list() {
		assert!(
			name == "FrontSide" || FIELD_LIST.contains(&name.as_str()),
			"unknown field {name}"
		);
	}
}

#[test]
fn real_card_files_use_every_field() {
	let name_list = real_token_name_list();

	for field in FIELD_LIST.iter().filter(|field| **field != "id") {
		assert!(name_list.iter().any(|name| name == field), "unused {field}");
	}
}

#[test]
fn real_fronts_are_conditional() {
	let mut guard_list: Vec<(String, String)> = SLOT_LIST
		.iter()
		.map(|slot| (format!("picture_{slot}"), format!("picture_{slot}")))
		.collect();
	guard_list.push(("table".to_owned(), "number".to_owned()));
	guard_list.push(("symbol".to_owned(), "symbol".to_owned()));

	for (card, field) in guard_list {
		let template = real_template(&card);
		let front = template.front.trim();

		assert!(front.starts_with(&format!("{{{{#{field}}}}}")), "{card}");
		assert!(front.ends_with(&format!("{{{{/{field}}}}}")), "{card}");
		assert!(front.contains(&format!("{{{{{field}}}}}")), "{card}");
	}
}

fn cell_number_list(text: &str) -> Vec<u16> {
	text.split("class=\"c")
		.skip(1)
		.filter_map(|part| part.split_once('"'))
		.filter_map(|(number, _)| number.parse().ok())
		.collect()
}

#[test]
fn real_grid_has_118_cells() {
	let front = real_template("table").front;
	let mut number_list = cell_number_list(&front);
	number_list.sort_unstable();

	assert_eq!(number_list, (1..=118).collect::<Vec<u16>>());
	assert!(front.contains("at{{number}}"));
}

#[test]
fn real_highlight_rule_per_number() {
	let css = committed_model().css;

	for number in 1_u16..=118 {
		let rule = format!(".at{number} .c{number} ");
		assert_eq!(css.matches(&rule).count(), 1, "{rule}");
	}
}

#[test]
fn real_fact_back_omits_hook_section() {
	for template in committed_model().template_list {
		let shows_hook = template.back.contains("{{hook}}");

		assert_eq!(shows_hook, template.name != "fact", "{}", template.name);
	}
	assert!(real_template("fact").front.contains("{{hook}}"));
}

#[test]
fn real_element_backs_show_grid_except_table() {
	for template in committed_model().template_list {
		let shows_grid = template.back.contains("at{{number}}");

		assert_eq!(shows_grid, template.name != "table", "{}", template.name);
	}
}

#[test]
fn real_templates_hold_no_marker() {
	for template in committed_model().template_list {
		assert!(!template.front.contains('@'), "{} front", template.name);
		assert!(!template.back.contains('@'), "{} back", template.name);
	}
}

#[test]
fn views_icon_is_inline_svg() {
	assert!(committed_model().css.contains("data:image/svg+xml"));
}
