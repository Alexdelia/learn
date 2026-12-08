extern crate alloc;

use alloc::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anki::{Collection as _, Model, NewNote, Review};
use chemistry::Chemistry;
use item::SLOT_LIST;
use store::Store;
use subject::Subject as _;
use test_support::FakeCollection;

use crate::error::Error;
use crate::model::{CARD_LIST, ModelChange, ensure_model, load_model};
use crate::note::FIELD_LIST;

const MODEL_NAME: &str = "learn-chemistry";

fn committed() -> Store {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../chemistry");
	Store::new(root)
}

fn temp_store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let card = directory.path().join("card");
	fs::create_dir_all(&card).unwrap();
	for name in ["fact", "picture", "table", "symbol", "name", "number"] {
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
	fs::write(card.join("type.css"), "type").unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

fn committed_model() -> Model {
	load_model(&committed(), &Chemistry.name()).unwrap()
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
		FIELD_LIST
	);
}

#[test]
fn updates_existing_model() {
	let collection = FakeCollection::new();
	let (_directory, store) = temp_store();
	let old = committed_model();
	ensure_ok(&collection, &old);

	ensure_ok(&collection, &load_model(&store, &Chemistry.name()).unwrap());

	assert_eq!(
		collection.css_of(MODEL_NAME).unwrap(),
		"css\nhead\ntable\ntype"
	);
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
fn committed_templates_load() {
	let model = committed_model();

	assert_eq!(model.name, MODEL_NAME);
	assert_ne!(model.css, "");
	for template in &model.template_list {
		let shows_sheet = template.back.contains("{{kind}}") && template.back.contains("{{rank}}");

		assert_ne!(template.front, "");
		assert_eq!(shows_sheet, template.name != "number", "{}", template.name);
	}
}

#[test]
fn missing_card_file_is_error() {
	let (directory, store) = temp_store();
	fs::remove_file(directory.path().join("card/style.css")).unwrap();

	assert_eq!(
		load_model(&store, &Chemistry.name()).unwrap_err(),
		Error::MissingFile("card/style.css".to_owned())
	);
}

#[test]
fn unreadable_card_file_is_store_error() {
	let (directory, store) = temp_store();
	let path = directory.path().join("card/style.css");
	fs::remove_file(&path).unwrap();
	fs::create_dir_all(&path).unwrap();

	assert!(matches!(
		load_model(&store, &Chemistry.name()).unwrap_err(),
		Error::Store(_)
	));
}

#[test]
fn missing_template_file_is_error() {
	let (directory, store) = temp_store();
	fs::remove_file(directory.path().join("card/fact_back.html")).unwrap();

	assert_eq!(
		load_model(&store, &Chemistry.name()).unwrap_err(),
		Error::MissingFile("card/fact_back.html".to_owned())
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
			expected: CARD_LIST.iter().map(|name| (*name).to_owned()).collect(),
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

#[test]
fn missing_front_file_is_error() {
	let (directory, store) = temp_store();
	fs::remove_file(directory.path().join("card/fact_front.html")).unwrap();

	assert_eq!(
		load_model(&store, &Chemistry.name()).unwrap_err(),
		Error::MissingFile("card/fact_front.html".to_owned())
	);
}

#[test]
fn invalid_utf8_card_file_is_error() {
	let (directory, store) = temp_store();
	fs::write(directory.path().join("card/style.css"), [0xff_u8, 0xfe]).unwrap();

	let error = load_model(&store, &Chemistry.name()).unwrap_err();

	assert_eq!(
		error,
		Error::Store(store::Error::Decode {
			path: directory.path().join("card/style.css")
		})
	);
}

fn field_of_token(token: &str) -> String {
	let trimmed = token.trim_start_matches(['#', '^', '/']);
	let untyped = trimmed.strip_prefix("type:").unwrap_or(trimmed);
	untyped.strip_prefix("nc:").unwrap_or(untyped).to_owned()
}

fn token_name_list(text: &str) -> Vec<String> {
	text.split("{{")
		.skip(1)
		.filter_map(|part| part.split_once("}}"))
		.map(|(token, _)| field_of_token(token))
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
			"symbol",
			"name",
			"number"
		]
	);
	let (_directory, store) = temp_store();
	let name_list: Vec<String> = load_model(&store, &Chemistry.name())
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
	let model = load_model(&store, &Chemistry.name()).unwrap();

	let picture = &model.template_list[4];

	assert_eq!(picture.name, "picture_4");
	assert_eq!(picture.front, "picture 4 front");
	assert_eq!(picture.back, "picture 4 back");
	assert_eq!(model.template_list[0].front, "fact @slot@ front");
}

#[test]
fn css_joins_files() {
	let (_directory, store) = temp_store();

	assert_eq!(
		load_model(&store, &Chemistry.name()).unwrap().css,
		"css\nhead\ntable\ntype"
	);
}

#[test]
fn missing_include_in_template_is_error() {
	let (directory, store) = temp_store();
	fs::write(directory.path().join("card/symbol_back.html"), "@absent@\n").unwrap();

	assert_eq!(
		load_model(&store, &Chemistry.name()).unwrap_err(),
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
		let hides_hook = ["fact", "number"].contains(&template.name.as_str());

		assert_eq!(shows_hook, !hides_hook, "{}", template.name);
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

fn name_cue_template_list() -> Vec<anki::Template> {
	committed_model()
		.template_list
		.into_iter()
		.filter(|template| !["name", "number"].contains(&template.name.as_str()))
		.collect()
}

#[test]
fn every_name_cue_card_types_the_name() {
	let cue_list = name_cue_template_list();

	assert_eq!(cue_list.len(), 9);
	for template in cue_list {
		assert!(
			template.front.contains("{{type:nc:name}}"),
			"{} front",
			template.name
		);
		assert!(
			template.back.contains("{{type:nc:name}}"),
			"{} back",
			template.name
		);
		assert!(
			!template.front.contains("{{type:symbol}}"),
			"{} front",
			template.name
		);
	}
}

#[test]
fn name_card_types_the_symbol_only_for_symbols() {
	let template = real_template("name");
	let front = template.front.trim();

	assert!(front.starts_with("{{#symbol}}"));
	assert!(front.ends_with("{{/symbol}}"));
	assert!(front.contains("{{name}}"));
	assert!(front.contains("{{type:symbol}}"));
	assert!(!front.contains("{{type:nc:name}}"));
	assert!(template.back.contains("{{type:symbol}}"));
	assert!(template.back.contains("{{FrontSide}}"));
	assert!(!template.back.contains("{{type:nc:name}}"));
}

#[test]
fn back_shows_variant() {
	for template in name_cue_template_list() {
		let comparison = template.back.find("{{type:nc:name}}").unwrap();
		let variant = template.back.find("{{name_variant}}").unwrap();
		let sheet = template.back.find("class=\"sheet").unwrap();

		assert!(comparison < variant && variant < sheet, "{}", template.name);
		assert!(
			template.back.contains("{{#name_variant}}")
				&& template.back.contains("{{/name_variant}}"),
			"{}",
			template.name
		);
	}
}

#[test]
fn field_list_ends_with_name_variant() {
	assert_eq!(FIELD_LIST.len(), 35);
	assert_eq!(FIELD_LIST.last(), Some(&"name_variant"));
	assert_eq!(FIELD_LIST[33], "caption_6");
}

#[test]
fn card_list_ends_with_number() {
	assert_eq!(CARD_LIST.len(), 11);
	assert_eq!(CARD_LIST.last(), Some(&"number"));
	assert_eq!(CARD_LIST[9], "name");
}

#[test]
fn number_card_only_for_element() {
	let template = real_template("number");
	let front = template.front.trim();

	assert!(front.starts_with("{{#number}}"));
	assert!(front.ends_with("{{/number}}"));
	assert!(front.contains("{{name}}"));
	assert!(front.contains("{{type:number}}"));
}

#[test]
fn number_front_hides_answer() {
	let front = real_template("number").front;

	assert_eq!(front.matches("{{type:number}}").count(), 1);
	assert_eq!(
		front.matches("number}}").count(),
		3,
		"only the guard and the typed box name number"
	);
	for hidden in [
		"{{number}}",
		"at{{",
		"class=\"grid",
		"{{symbol}}",
		"{{hook}}",
	] {
		assert!(!front.contains(hidden), "{hidden}");
	}
	assert_eq!(front.matches("{{type:").count(), 1);
}

#[test]
fn number_back_shows_grid_cell() {
	let back = real_template("number").back;
	let answer = back.find("<hr id=\"answer\">").unwrap();
	let typed = back.find("{{type:number}}").unwrap();
	let grid = back.find("grid at{{number}}").unwrap();

	assert!(back.starts_with("{{FrontSide}}"));
	assert!(answer < typed && typed < grid);
	assert_eq!(back.matches("{{type:").count(), 1);
	assert_eq!(back.matches("{{type:number}}").count(), 1);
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
	let alloy = seed_note(&collection, "steel");
	let reviewed = collection.notes_info(&[element]).unwrap()[0].card_list[0];
	let review = Review {
		ease: 3,
		interval: 3,
		time_ms: 1_795_908_600_000,
	};
	collection.seed_reviews(reviewed, vec![review]);
	let card_count = |note: u64| collection.notes_info(&[note]).unwrap()[0].card_list.len();
	let element_before = card_count(element);
	let alloy_before = card_count(alloy);

	assert_eq!(ensure_model(&collection, &model), Ok(ModelChange::Appended));

	assert_eq!(
		collection.model_templates(MODEL_NAME).unwrap(),
		model.template_list
	);
	assert_eq!(card_count(element), element_before + 1);
	assert_eq!(card_count(alloy), alloy_before);
	assert_eq!(
		collection.reviews_of_cards(&[reviewed]).unwrap()[&reviewed],
		[review]
	);
}

#[test]
fn real_type_answer_is_never_case_insensitive() {
	for template in committed_model().template_list {
		assert!(!template.front.contains(":ci:"), "{}", template.name);
		assert!(!template.back.contains(":ci:"), "{}", template.name);
	}
}

#[test]
fn real_typed_box_is_styled() {
	let css = committed_model().css;

	for needle in [
		"#typeans",
		".typeGood",
		".typeBad",
		".typeMissed",
		".nightMode",
		".variant",
		".cue-name",
	] {
		assert!(css.contains(needle), "{needle}");
	}
	assert!(css.contains("@media"));
}

#[test]
fn every_template_side_has_one_type_field() {
	for template in committed_model().template_list {
		assert_eq!(
			template.front.matches("{{type:").count(),
			1,
			"{} front",
			template.name
		);
		assert_eq!(
			template.back.matches("{{type:").count(),
			1,
			"{} back",
			template.name
		);
	}
}
