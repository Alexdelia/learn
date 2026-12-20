extern crate alloc;

use alloc::collections::BTreeMap;
use core::cell::{Cell, RefCell};

use anki::{DesktopFile, DesktopRead, DesktopState, DesktopWrite, Error};
use serde_json::Value;

type Section = BTreeMap<String, Value>;

#[derive(Debug, Default)]
pub struct FakeDesktopFile {
	base: RefCell<Option<Section>>,
	file: RefCell<Option<Section>>,
	forced_state: Option<DesktopState>,
	write_count: Cell<usize>,
}

impl FakeDesktopFile {
	#[must_use]
	pub fn base(&self) -> Option<Section> {
		self.base.borrow().clone()
	}

	#[must_use]
	pub fn file(&self) -> Option<Section> {
		self.file.borrow().clone()
	}

	fn file_state(&self) -> DesktopState {
		if self.file.borrow().is_some() {
			DesktopState::Ready
		} else {
			DesktopState::Missing
		}
	}

	#[must_use]
	pub fn new() -> Self {
		Self::default()
	}

	#[must_use]
	pub fn with_base(self, base: Section) -> Self {
		Self {
			base: RefCell::new(Some(base)),
			..self
		}
	}

	#[must_use]
	pub fn with_file(self, setting: Section) -> Self {
		Self {
			file: RefCell::new(Some(setting)),
			..self
		}
	}

	#[must_use]
	pub fn with_state(self, state: DesktopState) -> Self {
		Self {
			forced_state: Some(state),
			..self
		}
	}

	#[must_use]
	pub const fn write_count(&self) -> usize {
		self.write_count.get()
	}
}

impl DesktopFile for FakeDesktopFile {
	fn desktop_setting(&self, _profile: &str) -> Result<DesktopRead, Error> {
		Ok(DesktopRead {
			base: self.base(),
			setting: self.file().unwrap_or_default(),
			state: self.forced_state.unwrap_or_else(|| self.file_state()),
		})
	}

	fn set_desktop_setting(&self, _profile: &str, write: &DesktopWrite) -> Result<(), Error> {
		let mut file = self.file.borrow_mut();
		let stored = file.get_or_insert_with(Section::new);
		for (key, value) in &write.change {
			if value.is_null() {
				drop(stored.remove(key));
			} else {
				drop(stored.insert(key.clone(), value.clone()));
			}
		}
		*self.base.borrow_mut() = Some(write.base.clone());
		self.write_count
			.set(self.write_count.get().saturating_add(1));
		Ok(())
	}
}
