use anki::{Account as _, Error};

use crate::account::FakeAccount;

#[test]
fn login_records_credentials_and_succeeds() {
	let account = FakeAccount::new();

	account.login("user", "pass").unwrap();

	assert_eq!(
		account.login_list(),
		[("user".to_owned(), "pass".to_owned())]
	);
}

#[test]
fn failing_login_records_and_returns_error() {
	let error = Error::Anki("refused".to_owned());
	let account = FakeAccount::failing(error.clone());

	assert_eq!(account.login("user", "bad"), Err(error));
	assert_eq!(account.login_list().len(), 1);
}
