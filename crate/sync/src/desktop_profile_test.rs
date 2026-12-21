use store::Store;

use crate::desktop_profile::desktop_profile;
use crate::error::Error;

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
fn missing_file_or_key_gives_none() {
	for text in [None, Some("optimize_every_days = 7\n")] {
		let (_directory, store) = store_with(text);
		assert_eq!(desktop_profile(&store), Ok(None), "{text:?}");
	}
}

#[test]
fn key_gives_profile_name() {
	let (_directory, store) = store_with(Some("desktop_profile = \"Main \u{e9}\"\n"));
	assert_eq!(desktop_profile(&store), Ok(Some("Main \u{e9}".to_owned())));
}

#[test]
fn non_string_is_parse_error_naming_key() {
	let (_directory, store) = store_with(Some("desktop_profile = 1\n"));
	assert_eq!(
		desktop_profile(&store),
		Err(Error::Parse {
			file: LEARN_FILE.to_owned(),
			message: "desktop_profile: not a string".to_owned(),
		})
	);
}

#[test]
fn invalid_toml_is_parse_error_on_learn_file() {
	let (_directory, store) = store_with(Some("desktop_profile = \n"));
	assert!(
		matches!(desktop_profile(&store), Err(Error::Parse { file, message }) if file == LEARN_FILE && !message.is_empty())
	);
}
