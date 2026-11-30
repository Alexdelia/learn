use std::io::ErrorKind;

use terminal::Prompt as _;

use crate::prompt::FakePrompt;

#[test]
fn ask_returns_answers_in_order_and_records_labels() {
	let prompt = FakePrompt::new(&["user", "other"], &["pass"]);

	assert_eq!(prompt.ask("name: ").unwrap(), "user");
	assert_eq!(prompt.ask_secret("password: ").unwrap(), "pass");
	assert_eq!(prompt.ask("again: ").unwrap(), "other");
	assert_eq!(prompt.label_list(), ["name: ", "password: ", "again: "]);
}

#[test]
fn exhausted_answers_are_end_of_input() {
	let prompt = FakePrompt::new(&[], &[]);

	assert_eq!(
		prompt.ask("name: ").unwrap_err().kind(),
		ErrorKind::UnexpectedEof
	);
	assert_eq!(
		prompt.ask_secret("password: ").unwrap_err().kind(),
		ErrorKind::UnexpectedEof
	);
}
