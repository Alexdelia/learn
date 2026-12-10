use core::cell::{Cell, RefCell};
use core::time::Duration;

use crate::error::Error;
use crate::retry::Retry;
use crate::sleep::Sleep;
use crate::transport::Transport;

struct Scripted {
	answer_list: RefCell<Vec<Result<String, Error>>>,
	call_count: Cell<usize>,
}

impl Scripted {
	fn new(answer_list: Vec<Result<String, Error>>) -> Self {
		Self {
			answer_list: RefCell::new(answer_list.into_iter().rev().collect()),
			call_count: Cell::new(0),
		}
	}

	fn next(&self) -> Result<String, Error> {
		self.call_count.set(self.call_count.get().saturating_add(1));
		self.answer_list
			.borrow_mut()
			.pop()
			.expect("scripted answer left")
	}
}

impl Transport for Scripted {
	fn get(&self, _url: &str) -> Result<Vec<u8>, Error> {
		self.next().map(String::into_bytes)
	}

	fn post_json(&self, _url: &str, _body: &str) -> Result<String, Error> {
		self.next()
	}
}

#[derive(Default)]
struct Recording {
	duration_list: RefCell<Vec<Duration>>,
}

impl Sleep for Recording {
	fn sleep(&self, duration: Duration) {
		self.duration_list.borrow_mut().push(duration);
	}
}

fn status(code: u16) -> Error {
	Error::Status {
		code,
		url: "u".to_owned(),
	}
}

fn seconds(second_list: &[u64]) -> Vec<Duration> {
	second_list
		.iter()
		.map(|second| Duration::from_secs(*second))
		.collect()
}

#[test]
fn retried_until_success() {
	let inner = Scripted::new(vec![
		Err(status(429)),
		Err(status(503)),
		Ok("body".to_owned()),
	]);
	let sleeper = Recording::default();

	let got = Retry::new(&inner, &sleeper).get("u");

	assert_eq!(got, Ok(b"body".to_vec()));
	assert_eq!(sleeper.duration_list.borrow().len(), 2);
}

#[test]
fn backoff_doubles() {
	let inner = Scripted::new(vec![
		Err(status(429)),
		Err(status(503)),
		Err(status(429)),
		Err(status(429)),
		Ok("body".to_owned()),
	]);
	let sleeper = Recording::default();

	let got = Retry::new(&inner, &sleeper).get("u");

	assert_eq!(got, Ok(b"body".to_vec()));
	assert_eq!(*sleeper.duration_list.borrow(), seconds(&[5, 10, 20, 40]));
}

#[test]
fn gives_up_after_4_retries() {
	let inner = Scripted::new(vec![
		Err(status(429)),
		Err(status(429)),
		Err(status(429)),
		Err(status(429)),
		Err(status(503)),
	]);
	let sleeper = Recording::default();

	let got = Retry::new(&inner, &sleeper).get("u");

	assert_eq!(got, Err(status(503)));
	assert_eq!(inner.call_count.get(), 5);
	assert_eq!(*sleeper.duration_list.borrow(), seconds(&[5, 10, 20, 40]));
}

#[test]
fn other_status_not_retried() {
	let unreachable = Error::Unreachable {
		message: "m".to_owned(),
		url: "u".to_owned(),
	};
	for error in [status(404), unreachable] {
		let inner = Scripted::new(vec![Err(error.clone())]);
		let sleeper = Recording::default();

		let got = Retry::new(&inner, &sleeper).get("u");

		assert_eq!(got, Err(error));
		assert_eq!(inner.call_count.get(), 1);
		assert!(sleeper.duration_list.borrow().is_empty());
	}
}

#[test]
fn post_json_retried() {
	let inner = Scripted::new(vec![Err(status(503)), Ok("body".to_owned())]);
	let sleeper = Recording::default();

	let got = Retry::new(&inner, &sleeper).post_json("u", "{}");

	assert_eq!(got, Ok("body".to_owned()));
	assert_eq!(*sleeper.duration_list.borrow(), seconds(&[5]));

	let refused = Scripted::new(vec![Err(status(404))]);
	let quiet = Recording::default();
	assert_eq!(
		Retry::new(&refused, &quiet).post_json("u", "{}"),
		Err(status(404))
	);
	assert!(quiet.duration_list.borrow().is_empty());
}

#[test]
fn debug_names_type() {
	let inner = Scripted::new(vec![]);
	let sleeper = Recording::default();

	assert_eq!(
		format!("{:?}", Retry::new(&inner, &sleeper)),
		"Retry { .. }"
	);
}
