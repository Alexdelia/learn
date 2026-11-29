use crate::error::Error;
use crate::progress_step::locate;

#[test]
fn parse_error_is_moved_to_the_item_path() {
	let error = Error::Parse {
		file: "progress.toml".to_owned(),
		message: "bad".to_owned(),
	};

	assert_eq!(
		locate(error, "gold/progress.toml").to_string(),
		"gold/progress.toml: bad"
	);
}

#[test]
fn other_error_is_kept() {
	let error = Error::MissingFile("x".to_owned());

	assert_eq!(locate(error.clone(), "gold/progress.toml"), error);
}
