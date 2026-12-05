use anki::{Collection as _, Error, Model, Template};

use crate::collection::test_support::{model, new_note, ord_list, ready, template};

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
