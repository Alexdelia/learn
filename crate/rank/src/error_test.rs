use crate::error::Error;

#[test]
fn display_names_id() {
	let fetch = Error::Fetch {
		id: "iron".to_owned(),
		source: transport::Error::Unreachable {
			message: "refused".to_owned(),
			url: "http://a/".to_owned(),
		},
	};
	let decode = Error::Decode {
		id: "gold".to_owned(),
		message: "bad".to_owned(),
	};

	assert_eq!(fetch.to_string(), "iron: http://a/: unreachable: refused");
	assert_eq!(decode.to_string(), "gold: bad pageview body: bad");
}

#[test]
fn display_parse_item_and_store() {
	let item = Error::Item(item::Error::Parse {
		message: "m".to_owned(),
		what: "w".to_owned(),
	});
	let store = Error::Store(store::Error::NoItem("iron".to_owned()));

	assert_eq!(Error::parse(&"oops").to_string(), "rank.tsv: oops");
	assert_eq!(item.to_string(), "w: m");
	assert_eq!(store.to_string(), "iron: no such item");
}

#[test]
fn item_error_converts_by_cause() {
	let parse = item::Error::Parse {
		message: "m".to_owned(),
		what: "w".to_owned(),
	};

	assert_eq!(Error::from(parse.clone()), Error::Item(parse));
	assert_eq!(
		Error::from(item::Error::Store(store::Error::NoItem("iron".to_owned()))),
		Error::Store(store::Error::NoItem("iron".to_owned()))
	);
}
