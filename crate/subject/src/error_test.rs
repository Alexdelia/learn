use std::path::PathBuf;

use crate::error::Error;

#[test]
fn item_shows_id_and_message() {
	let error = Error::Item {
		id: "iron".to_owned(),
		message: "name is empty".to_owned(),
	};

	assert_eq!(error.to_string(), "iron: name is empty");
}

#[test]
fn missing_file_shows_path() {
	assert_eq!(
		Error::MissingFile("card/x".to_owned()).to_string(),
		"card/x: file is missing"
	);
}

#[test]
fn parse_shows_file_and_message() {
	let error = Error::Parse {
		file: "index.tsv".to_owned(),
		message: "bad header".to_owned(),
	};

	assert_eq!(error.to_string(), "index.tsv: bad header");
}

#[test]
fn store_shows_source() {
	let source = store::Error::NoItem("iron".to_owned());

	assert_eq!(Error::from(source.clone()), Error::Store(source));
	assert_eq!(
		Error::Store(store::Error::Decode {
			path: PathBuf::from("a/b"),
		})
		.to_string(),
		"a/b: not valid UTF-8"
	);
}

#[test]
fn load_shows_message() {
	assert_eq!(
		Error::Load("rank broke".to_owned()).to_string(),
		"rank broke"
	);
}
