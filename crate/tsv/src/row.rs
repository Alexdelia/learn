extern crate alloc;

use alloc::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Row {
	cell_by_name: BTreeMap<String, String>,
	line: usize,
}

impl Row {
	#[must_use]
	pub fn cell(&self, name: &str) -> &str {
		self.cell_by_name.get(name).map_or("", String::as_str)
	}

	#[must_use]
	pub const fn line(&self) -> usize {
		self.line
	}

	pub(crate) fn new(header: &[&str], cell_list: Vec<String>, line: usize) -> Self {
		let cell_by_name = header
			.iter()
			.map(|name| (*name).to_owned())
			.zip(cell_list)
			.collect();
		Self { cell_by_name, line }
	}
}
