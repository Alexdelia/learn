use crate::error::Error;

#[test]
fn conflict_names_file() {
	assert_eq!(
		Error::Conflict("anki/deck/chemistry/lapse.toml".to_owned()).to_string(),
		"resolve the conflict in anki/deck/chemistry/lapse.toml"
	);
}

#[test]
fn parse_names_file_and_message() {
	let error = Error::Parse {
		message: "bad".to_owned(),
		path: "anki/synced.toml".to_owned(),
	};

	assert_eq!(error.to_string(), "anki/synced.toml: bad");
}

#[test]
fn store_shows_source() {
	let error = Error::Store(store::Error::NoItem("iron".to_owned()));

	assert_eq!(error.to_string(), "iron: no such item");
}

#[test]
fn store_error_converts() {
	let error = Error::from(store::Error::NoItem("iron".to_owned()));

	assert_eq!(error, Error::Store(store::Error::NoItem("iron".to_owned())));
}

#[test]
fn bad_key_names_key() {
	assert_eq!(
		Error::BadKey("a b".to_owned()).to_string(),
		"a b: not a bare TOML key"
	);
}

#[test]
fn null_inside_names_key() {
	assert_eq!(
		Error::NullInside("weight".to_owned()).to_string(),
		"weight: null inside a list or object"
	);
}
