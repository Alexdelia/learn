extern crate alloc;

use alloc::collections::VecDeque;
use core::cell::RefCell;

use crate::channel::Channel;
use crate::error::Error;

const NO_REPLY: &str = "fake channel: no reply queued";

#[derive(Debug, Default)]
pub(crate) struct FakeChannel {
	reply_queue: RefCell<VecDeque<Result<String, Error>>>,
	request_list: RefCell<Vec<String>>,
}

impl FakeChannel {
	pub(crate) fn new() -> Self {
		Self::default()
	}

	pub(crate) fn reply(&self, reply: Result<String, Error>) {
		self.reply_queue.borrow_mut().push_back(reply);
	}

	pub(crate) fn request_list(&self) -> Vec<String> {
		self.request_list.borrow().clone()
	}
}

impl Channel for FakeChannel {
	fn exchange(&self, line: &str) -> Result<String, Error> {
		self.request_list.borrow_mut().push(line.to_owned());
		self.reply_queue
			.borrow_mut()
			.pop_front()
			.unwrap_or_else(|| Err(Error::Bridge(NO_REPLY.to_owned())))
	}
}
