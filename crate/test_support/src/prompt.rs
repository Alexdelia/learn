extern crate alloc;

use alloc::collections::VecDeque;
use core::cell::RefCell;
use std::io::{self, ErrorKind};

use terminal::Prompt;

#[derive(Debug, Default)]
pub struct FakePrompt {
	answer_queue: RefCell<VecDeque<String>>,
	label_list: RefCell<Vec<String>>,
	secret_queue: RefCell<VecDeque<String>>,
}

impl FakePrompt {
	#[must_use]
	pub fn label_list(&self) -> Vec<String> {
		self.label_list.borrow().clone()
	}

	#[must_use]
	pub fn new(answer_list: &[&str], secret_list: &[&str]) -> Self {
		Self {
			answer_queue: RefCell::new(owned(answer_list)),
			label_list: RefCell::default(),
			secret_queue: RefCell::new(owned(secret_list)),
		}
	}

	fn take(&self, label: &str, queue: &RefCell<VecDeque<String>>) -> io::Result<String> {
		self.label_list.borrow_mut().push(label.to_owned());
		queue
			.borrow_mut()
			.pop_front()
			.ok_or_else(|| ErrorKind::UnexpectedEof.into())
	}
}

impl Prompt for FakePrompt {
	fn ask(&self, label: &str) -> io::Result<String> {
		self.take(label, &self.answer_queue)
	}

	fn ask_secret(&self, label: &str) -> io::Result<String> {
		self.take(label, &self.secret_queue)
	}
}

fn owned(text_list: &[&str]) -> VecDeque<String> {
	text_list.iter().map(|&text| text.to_owned()).collect()
}
