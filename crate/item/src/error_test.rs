use std::path::PathBuf;

use crate::error::Error;

#[test]
fn io_display_names_path_and_message() {
	let error = Error::Io {
		message: "denied".to_owned(),
		path: PathBuf::from("chemistry/index.tsv"),
	};

	assert_eq!(error.to_string(), "chemistry/index.tsv: denied");
}

#[test]
fn parse_display_names_what_and_message() {
	let error = Error::Parse {
		message: "bad".to_owned(),
		what: "item".to_owned(),
	};

	assert_eq!(error.to_string(), "item: bad");
}
