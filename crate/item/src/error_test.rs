use crate::error::Error;

#[test]
fn parse_display_names_what_and_message() {
	let error = Error::Parse {
		message: "bad".to_owned(),
		what: "item".to_owned(),
	};

	assert_eq!(error.to_string(), "item: bad");
}

#[test]
fn store_shows_source_and_converts() {
	let error = Error::from(store::Error::NoItem("iron".to_owned()));

	assert_eq!(error, Error::Store(store::Error::NoItem("iron".to_owned())));
	assert_eq!(error.to_string(), "iron: no such item");
}
