use std::fs;
use std::path::Path;

use store::Store;
use subject::{Error, Subject as _};

use crate::geography::Geography;

fn real_store() -> Store {
	Store::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../geography"))
}

#[test]
fn model_reads_the_real_repo() {
	let model = Geography.model(&real_store()).unwrap();

	assert_eq!(model.name, "learn-geography");
	assert_eq!(model.field_list, crate::field_list());
	assert!(model.template_list[0].front.contains("learn-judge"));
	assert_ne!(model.css, "");
}

#[test]
fn cards_appended_after_population() {
	let model = Geography.model(&real_store()).unwrap();

	let name_list: Vec<&str> = model
		.template_list
		.iter()
		.map(|template| template.name.as_str())
		.collect();
	assert_eq!(
		name_list,
		[
			"flag_name",
			"map_name",
			"capital",
			"population",
			"name_map",
			"outline_name",
			"picture_name_3",
			"picture_name_4",
			"picture_name_5",
			"picture_name_6",
			"alpha_2",
			"alpha_2_name",
			"tld_name",
			"ioc_name",
			"script",
		]
	);
}

#[test]
fn picture_name_slot_expanded() {
	let model = Geography.model(&real_store()).unwrap();

	for template in &model.template_list {
		assert!(!template.front.contains("@slot@"), "{}", template.name);
		assert!(!template.back.contains("@slot@"), "{}", template.name);
	}
	let template = |name: &str| {
		model
			.template_list
			.iter()
			.find(|template| template.name == name)
			.unwrap()
	};
	for slot in 3_u8..=6_u8 {
		let card = template(&format!("picture_name_{slot}"));
		assert!(card.front.contains(&format!("{{{{picture_{slot}}}}}")));
		assert!(card.back.contains(&format!("{{{{caption_{slot}}}}}")));
		assert!(card.back.contains(&format!("{{{{description_{slot}}}}}")));
	}
}

#[test]
fn model_css_joins_style_then_movement() {
	let css = Geography.model(&real_store()).unwrap().css;

	assert!(css.find(".sheet").unwrap() < css.find(".government").unwrap());
}

#[test]
fn model_without_movement_css_is_an_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("card")).unwrap();
	fs::write(directory.path().join("card/style.css"), "css").unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert!(matches!(
		Geography.model(&store),
		Err(Error::MissingFile(file)) if file == "card/movement.css"
	));
}

#[test]
fn model_head_shows_rank_span() {
	let model = Geography.model(&real_store()).unwrap();

	for template in &model.template_list {
		assert!(
			template
				.back
				.contains("{{#rank}}<span class=\"rank\">{{rank}}</span>{{/rank}}"),
			"{}",
			template.name
		);
	}
}

fn real_rank_css() -> String {
	fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../geography/card/rank.css"))
		.unwrap()
}

#[test]
fn model_css_ends_with_rank() {
	let css = Geography.model(&real_store()).unwrap().css;

	assert!(css.ends_with(&real_rank_css()));
}

#[test]
fn rank_css_rules_stay_inside_the_head_rank() {
	let selector_list: Vec<String> = real_rank_css()
		.lines()
		.filter(|line| line.starts_with('.') && !line.contains("card"))
		.map(str::to_owned)
		.collect();

	assert_ne!(selector_list, Vec::<String>::new());
	for selector in selector_list {
		assert!(selector.starts_with(".meta .rank"), "{selector}");
	}
}

#[test]
fn model_without_rank_css_is_an_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("card")).unwrap();
	fs::write(directory.path().join("card/style.css"), "css").unwrap();
	fs::write(directory.path().join("card/movement.css"), "css").unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert!(matches!(
		Geography.model(&store),
		Err(Error::MissingFile(file)) if file == "card/rank.css"
	));
}

#[test]
fn model_without_card_folder_is_an_error() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert!(matches!(
		Geography.model(&store),
		Err(Error::MissingFile(_))
	));
}

#[test]
fn model_without_template_is_an_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("card")).unwrap();
	fs::write(directory.path().join("card/style.css"), "css").unwrap();
	fs::write(directory.path().join("card/movement.css"), "css").unwrap();
	fs::write(directory.path().join("card/rank.css"), "css").unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert!(matches!(
		Geography.model(&store),
		Err(Error::MissingFile(file)) if file == "card/flag_name_back.html"
	));
}

#[test]
fn model_without_front_is_an_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("card")).unwrap();
	fs::write(directory.path().join("card/style.css"), "css").unwrap();
	fs::write(directory.path().join("card/movement.css"), "css").unwrap();
	fs::write(directory.path().join("card/rank.css"), "css").unwrap();
	fs::write(directory.path().join("card/flag_name_back.html"), "back").unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert!(matches!(
		Geography.model(&store),
		Err(Error::MissingFile(file)) if file == "card/flag_name_front.html"
	));
}
