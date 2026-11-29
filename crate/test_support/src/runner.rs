use core::cell::RefCell;
use core::iter;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use process::{Output, Runner};

#[derive(Debug, Default)]
pub struct FakeRunner {
	call_list: RefCell<Vec<String>>,
	directory_list: RefCell<Vec<PathBuf>>,
	response_map: RefCell<HashMap<String, Output>>,
}

impl FakeRunner {
	#[must_use]
	pub fn call_list(&self) -> Vec<String> {
		self.call_list.borrow().clone()
	}

	#[must_use]
	pub fn directory_list(&self) -> Vec<PathBuf> {
		self.directory_list.borrow().clone()
	}

	#[must_use]
	pub fn new() -> Self {
		Self::default()
	}

	pub fn respond(&self, program_and_argument: &str, output: Output) {
		drop(
			self.response_map
				.borrow_mut()
				.insert(program_and_argument.to_owned(), output),
		);
	}
}

impl Runner for FakeRunner {
	fn run(&self, program: &str, argument_list: &[&str], directory: &Path) -> io::Result<Output> {
		let call = iter::once(program)
			.chain(argument_list.iter().copied())
			.collect::<Vec<_>>()
			.join(" ");
		let response = self.response_map.borrow().get(&call).cloned();
		self.call_list.borrow_mut().push(call.clone());
		self.directory_list
			.borrow_mut()
			.push(directory.to_path_buf());
		response.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, call))
	}
}
