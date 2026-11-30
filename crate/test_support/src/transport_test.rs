use transport::{Error, Transport as _};

use crate::transport::FakeTransport;

#[test]
fn get_returns_registered_body_and_is_recorded() {
	let fake = FakeTransport::new();
	fake.respond("http://a/", Ok(b"hi".to_vec()));

	assert_eq!(fake.get("http://a/").unwrap(), b"hi");
	assert_eq!(fake.request_list(), [("http://a/".to_owned(), None)]);
}

#[test]
fn post_json_returns_body_as_string_and_records_body() {
	let fake = FakeTransport::new();
	fake.respond("http://a/", Ok(b"ok".to_vec()));

	assert_eq!(fake.post_json("http://a/", "{}").unwrap(), "ok");
	assert_eq!(
		fake.request_list(),
		[("http://a/".to_owned(), Some("{}".to_owned()))]
	);
}

#[test]
fn registered_error_is_returned() {
	let fake = FakeTransport::new();
	let error = Error::Status {
		url: "http://a/".to_owned(),
		code: 500,
	};
	fake.respond("http://a/", Err(error.clone()));

	assert_eq!(fake.get("http://a/").unwrap_err(), error);
}

#[test]
fn unmatched_url_is_unreachable() {
	let fake = FakeTransport::new();

	assert_eq!(
		fake.get("http://b/").unwrap_err(),
		Error::Unreachable {
			message: "connection refused".to_owned(),
			url: "http://b/".to_owned()
		}
	);
}
