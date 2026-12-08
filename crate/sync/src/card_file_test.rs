use std::fs;

use store::Store;

use crate::card_file::expand;
use crate::error::Error;

fn store_with(file_list: &[(&str, &str)]) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("card")).unwrap();
	for &(name, text) in file_list {
		fs::write(directory.path().join("card").join(name), text).unwrap();
	}
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn include_line_is_replaced() {
	let (_directory, store) = store_with(&[("head.html", "<h1>{{name}}</h1>\n")]);

	let text = expand(&store, "top\n@head@\nbottom\n", None).unwrap();

	assert_eq!(text, "top\n<h1>{{name}}</h1>\nbottom\n");
}

#[test]
fn include_is_one_level_and_line_must_be_exact() {
	let (_directory, store) = store_with(&[("outer.html", "@inner@")]);

	let text = expand(&store, "@outer@\n x @outer@\n@@\n@outer@", None).unwrap();

	assert_eq!(text, "@inner@\n x @outer@\n@@\n@inner@");
}

#[test]
fn slot_marker_is_replaced() {
	let (_directory, store) = store_with(&[("part.html", "{{caption_@slot@}}\n")]);

	let text = expand(
		&store,
		"{{#picture_@slot@}}\n@part@\n{{/picture_@slot@}}",
		Some(4),
	)
	.unwrap();

	assert_eq!(text, "{{#picture_4}}\n{{caption_4}}\n{{/picture_4}}");
}

#[test]
fn slot_marker_is_kept_without_slot() {
	let (_directory, store) = store_with(&[]);

	assert_eq!(expand(&store, "a @slot@ b", None).unwrap(), "a @slot@ b");
}

#[test]
fn missing_include_is_missing_file_error() {
	let (_directory, store) = store_with(&[]);

	assert_eq!(
		expand(&store, "@sheet@\n", None).unwrap_err(),
		Error::MissingFile("card/sheet.html".to_owned())
	);
}

#[test]
fn include_name_is_lowercase_or_underscore() {
	let (_directory, store) = store_with(&[("picture_part.html", "part")]);

	let text = expand(&store, "@picture_part@\n@Head@\n@head-x@", None).unwrap();

	assert_eq!(text, "part\n@Head@\n@head-x@");
}
