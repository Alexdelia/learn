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
	let name_list: Vec<&str> = model
		.template_list
		.iter()
		.map(|template| template.name.as_str())
		.collect();
	assert_eq!(
		name_list,
		["flag_name", "map_name", "capital", "population"]
	);
	assert!(model.template_list[0].front.contains("learn-judge"));
	assert_ne!(model.css, "");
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
	fs::write(directory.path().join("card/flag_name_back.html"), "back").unwrap();
	let store = Store::new(directory.path().to_path_buf());

	assert!(matches!(
		Geography.model(&store),
		Err(Error::MissingFile(file)) if file == "card/flag_name_front.html"
	));
}
