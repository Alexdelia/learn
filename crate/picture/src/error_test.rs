use crate::error::Error;

#[test]
fn display_each_variant() {
	let fetch = Error::from(transport::Error::Unreachable {
		message: "refused".to_owned(),
		url: "http://a/".to_owned(),
	});
	let item = Error::from(item::Error::Parse {
		message: "m".to_owned(),
		what: "w".to_owned(),
	});

	assert_eq!(
		Error::Decode("bad".to_owned()).to_string(),
		"bad Commons body: bad"
	);
	assert_eq!(fetch.to_string(), "http://a/: unreachable: refused");
	assert_eq!(
		Error::NotFound("X.jpg".to_owned()).to_string(),
		"X.jpg: not on Commons"
	);
	assert_eq!(item.to_string(), "w: m");
}

#[test]
fn item_error_converts_by_cause() {
	assert_eq!(
		Error::from(item::Error::Store(store::Error::NoItem("iron".to_owned()))),
		Error::Store(store::Error::NoItem("iron".to_owned()))
	);
	assert_eq!(
		Error::from(store::Error::NoItem("iron".to_owned())).to_string(),
		"iron: no such item"
	);
}

#[test]
fn image_error_names_image() {
	assert_eq!(
		Error::Image("too wide".to_owned()).to_string(),
		"bad image: too wide"
	);
}
