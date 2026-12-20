use store::Store;

use crate::error::Error;
use crate::learn_file::{LEARN_FILE, learn_document, parse_error};

fn store_with(text: Option<&str>) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	if let Some(content) = text {
		store.write(LEARN_FILE, content.as_bytes()).unwrap();
	}
	(directory, store)
}

#[test]
fn missing_learn_file_is_none() {
	let (_directory, store) = store_with(None);
	assert!(matches!(learn_document(&store), Ok(None)));
}

#[test]
fn learn_file_parses_to_document() {
	let (_directory, store) = store_with(Some("a = 1\n"));
	let document = learn_document(&store).unwrap().unwrap();
	assert_eq!(
		document.get("a").and_then(toml_edit::Item::as_integer),
		Some(1)
	);
}

#[test]
fn invalid_toml_is_parse_error_on_learn_file() {
	let (_directory, store) = store_with(Some("a = \n"));
	assert!(matches!(
		learn_document(&store),
		Err(Error::Parse { file, message }) if file == LEARN_FILE && !message.is_empty()
	));
}

#[test]
fn parse_error_names_learn_file() {
	assert_eq!(
		parse_error(&"bad"),
		Error::Parse {
			file: "anki/learn.toml".to_owned(),
			message: "bad".to_owned(),
		}
	);
}
