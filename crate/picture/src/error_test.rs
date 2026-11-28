use crate::error::Error;

#[test]
fn display_each_variant() {
	let fetch = Error::from(transport::Error::Unreachable {
		url: "http://a/".to_owned(),
	});
	let store = Error::from(item::Error::Parse {
		message: "m".to_owned(),
		what: "w".to_owned(),
	});

	assert_eq!(
		Error::Decode("bad".to_owned()).to_string(),
		"bad Commons body: bad"
	);
	assert_eq!(fetch.to_string(), "http://a/: unreachable");
	assert_eq!(
		Error::NoItem("iron".to_owned()).to_string(),
		"iron: no such item"
	);
	assert_eq!(
		Error::NotFound("X.jpg".to_owned()).to_string(),
		"X.jpg: not on Commons"
	);
	assert_eq!(store.to_string(), "w: m");
}
