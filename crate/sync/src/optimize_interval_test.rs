use std::fs;

use store::Store;

use crate::error::Error;
use crate::optimize_interval::optimize_every_days;

const LEARN_FILE: &str = "anki/learn.toml";

fn store_with(text: Option<&str>) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	if let Some(content) = text {
		store.write(LEARN_FILE, content.as_bytes()).unwrap();
	}
	(directory, store)
}

#[test]
fn missing_learn_file_gives_30_days() {
	let (_directory, store) = store_with(None);
	assert_eq!(optimize_every_days(&store), Ok(30));
}

#[test]
fn missing_key_gives_30_days() {
	let (_directory, store) = store_with(Some("other = 1\n"));
	assert_eq!(optimize_every_days(&store), Ok(30));
}

#[test]
fn key_sets_interval() {
	let (_directory, store) = store_with(Some("optimize_every_days = 7\n"));
	assert_eq!(optimize_every_days(&store), Ok(7));
}

#[test]
fn non_number_is_parse_error_naming_key() {
	for text in [
		"optimize_every_days = \"7\"\n",
		"optimize_every_days = -1\n",
		"optimize_every_days = 70000\n",
	] {
		let (_directory, store) = store_with(Some(text));
		assert_eq!(
			optimize_every_days(&store),
			Err(Error::Parse {
				file: LEARN_FILE.to_owned(),
				message: "optimize_every_days: not a whole number of days from 0 to 65535"
					.to_owned(),
			}),
			"{text}"
		);
	}
}

#[test]
fn invalid_toml_is_parse_error() {
	let (_directory, store) = store_with(Some("optimize_every_days = \n"));
	assert!(matches!(
		optimize_every_days(&store),
		Err(Error::Parse { file, message }) if file == LEARN_FILE && !message.is_empty()
	));
}

#[test]
fn unreadable_learn_file_is_store_error() {
	let (directory, store) = store_with(None);
	fs::create_dir_all(directory.path().join(LEARN_FILE)).unwrap();

	assert!(matches!(optimize_every_days(&store), Err(Error::Store(_))));
}
