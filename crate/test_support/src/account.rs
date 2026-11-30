use core::cell::RefCell;

use anki::{Account, Error};

#[derive(Debug, Default)]
pub struct FakeAccount {
	failure: Option<Error>,
	login_list: RefCell<Vec<(String, String)>>,
}

impl FakeAccount {
	#[must_use]
	pub fn failing(error: Error) -> Self {
		Self {
			failure: Some(error),
			login_list: RefCell::default(),
		}
	}

	#[must_use]
	pub fn login_list(&self) -> Vec<(String, String)> {
		self.login_list.borrow().clone()
	}

	#[must_use]
	pub fn new() -> Self {
		Self::default()
	}
}

impl Account for FakeAccount {
	fn login(&self, username: &str, password: &str) -> Result<(), Error> {
		self.login_list
			.borrow_mut()
			.push((username.to_owned(), password.to_owned()));
		self.failure.clone().map_or(Ok(()), Err)
	}
}
