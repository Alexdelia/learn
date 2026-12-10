use crate::error::Error;

#[test]
fn display_names_what_failed() {
	let decode = Error::Decode {
		what: "wikidata".to_owned(),
		message: "bad".to_owned(),
	};
	let encode = Error::Encode {
		what: "source/pew.json".to_owned(),
		message: "refused".to_owned(),
	};
	let fetch = Error::Fetch(transport::Error::Status {
		code: 429,
		url: "https://a/".to_owned(),
	});
	let store = Error::Store(store::Error::NoItem("x".to_owned()));

	assert_eq!(decode.to_string(), "wikidata: bad body: bad");
	assert_eq!(
		Error::DuplicateAlpha3("NLD".to_owned()).to_string(),
		"wikidata: NLD on several items"
	);
	assert_eq!(
		encode.to_string(),
		"source/pew.json: cannot encode: refused"
	);
	assert_eq!(fetch.to_string(), "https://a/: status 429");
	assert_eq!(
		Error::Pew("no Year column".to_owned()).to_string(),
		"Pew CSV: no Year column"
	);
	assert_eq!(store.to_string(), "x: no such item");
}

#[test]
fn review_display_names_review() {
	assert_eq!(Error::Review("bad".to_owned()).to_string(), "review: bad");
}

#[test]
fn duplicate_entry_display_names_entry() {
	assert_eq!(
		Error::DuplicateEntry("france".to_owned()).to_string(),
		"two Wikidata rows map to entry france"
	);
}

#[test]
fn entry_display_names_entry() {
	assert_eq!(
		Error::Entry {
			id: "france".to_owned(),
			message: "population: not a table".to_owned()
		}
		.to_string(),
		"france: population: not a table"
	);
}
