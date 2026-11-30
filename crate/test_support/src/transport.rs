use core::cell::RefCell;
use std::collections::HashMap;

use transport::{Error, Transport};

const REFUSED: &str = "connection refused";

type Response = Result<Vec<u8>, Error>;

#[derive(Debug, Default)]
pub struct FakeTransport {
	request_list: RefCell<Vec<(String, Option<String>)>>,
	response_map: RefCell<HashMap<String, Response>>,
}

impl FakeTransport {
	fn answer(&self, url: &str, body: Option<&str>) -> Response {
		self.request_list
			.borrow_mut()
			.push((url.to_owned(), body.map(str::to_owned)));
		self.response_map
			.borrow()
			.get(url)
			.cloned()
			.unwrap_or_else(|| {
				Err(Error::Unreachable {
					message: REFUSED.to_owned(),
					url: url.to_owned(),
				})
			})
	}

	#[must_use]
	pub fn new() -> Self {
		Self::default()
	}

	#[must_use]
	pub fn request_list(&self) -> Vec<(String, Option<String>)> {
		self.request_list.borrow().clone()
	}

	pub fn respond(&self, url: &str, response: Response) {
		drop(
			self.response_map
				.borrow_mut()
				.insert(url.to_owned(), response),
		);
	}
}

impl Transport for FakeTransport {
	fn get(&self, url: &str) -> Response {
		self.answer(url, None)
	}

	fn post_json(&self, url: &str, body: &str) -> Result<String, Error> {
		self.answer(url, Some(body))
			.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
	}
}
