use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

use crate::error::Error;
use crate::root_entry::{RootEntry, RootEntryKind};

const ITEM_FILE: &str = "item.toml";

#[derive(Clone, Debug)]
pub struct Store {
	root: PathBuf,
}

impl Store {
	pub fn check_item(&self, id: &str) -> Result<(), Error> {
		if is_folder_name(id) && self.root.join(item_path(id)).is_file() {
			Ok(())
		} else {
			Err(Error::NoItem(id.to_owned()))
		}
	}

	pub fn file_tree(&self, relative_dir: &str) -> Result<Vec<String>, Error> {
		let mut path_list = Vec::new();
		collect_file(&self.root, relative_dir, &mut path_list)?;
		path_list.sort_unstable();
		Ok(path_list)
	}

	pub fn item_id_list(&self) -> Result<Vec<String>, Error> {
		let mut id_list: Vec<String> = entry_list_or_empty(&self.root)?
			.iter()
			.filter(|entry| entry.path().join(ITEM_FILE).is_file())
			.map(|entry| entry.file_name().to_string_lossy().into_owned())
			.collect();
		id_list.sort_unstable();
		Ok(id_list)
	}

	pub fn item_text(&self, id: &str) -> Result<String, Error> {
		self.read_text(&item_path(id))?
			.ok_or_else(|| Error::NoItem(id.to_owned()))
	}

	pub fn list(&self, relative_dir: &str) -> Result<Vec<String>, Error> {
		let mut name_list: Vec<String> = entry_list(&self.root.join(relative_dir))?
			.iter()
			.filter(|entry| entry.path().is_file())
			.map(|entry| entry.file_name().to_string_lossy().into_owned())
			.collect();
		name_list.sort_unstable();
		Ok(name_list)
	}

	#[must_use]
	pub const fn new(root: PathBuf) -> Self {
		Self { root }
	}

	pub fn read(&self, relative: &str) -> Result<Option<Vec<u8>>, Error> {
		let path = self.root.join(relative);
		match fs::read(&path) {
			Ok(bytes) => Ok(Some(bytes)),
			Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
			Err(error) => Err(Error::io(&path, &error)),
		}
	}

	pub fn read_required_text(&self, relative: &str) -> Result<String, Error> {
		let path = self.root.join(relative);
		at(&path, fs::read_to_string(&path))
	}

	pub fn read_text(&self, relative: &str) -> Result<Option<String>, Error> {
		self.read(relative)?
			.map(|bytes| {
				String::from_utf8(bytes).map_err(|_invalid| Error::Decode {
					path: self.root.join(relative),
				})
			})
			.transpose()
	}

	pub fn remove(&self, relative: &str) -> Result<(), Error> {
		let path = self.root.join(relative);
		at(&path, fs::remove_file(&path))
	}

	pub fn remove_item(&self, id: &str) -> Result<(), Error> {
		self.check_item(id)?;
		let path = self.root.join(id);
		at(&path, fs::remove_dir_all(&path))
	}

	pub fn root_entry_list(&self) -> Result<Vec<RootEntry>, Error> {
		let mut root_entry_list: Vec<RootEntry> = entry_list_or_empty(&self.root)?
			.iter()
			.map(|entry| RootEntry {
				kind: root_entry_kind(&entry.path()),
				name: entry.file_name().to_string_lossy().into_owned(),
			})
			.collect();
		root_entry_list.sort_unstable_by(|left, right| left.name.cmp(&right.name));
		Ok(root_entry_list)
	}

	pub fn write(&self, relative: &str, bytes: &[u8]) -> Result<(), Error> {
		let path = self.root.join(relative);
		let parent = path.parent().unwrap_or(&self.root);
		at(parent, fs::create_dir_all(parent))?;
		at(&path, fs::write(&path, bytes))
	}

	pub fn write_item_text(&self, id: &str, text: &str) -> Result<(), Error> {
		self.write(&item_path(id), text.as_bytes())
	}
}

fn root_entry_kind(path: &Path) -> RootEntryKind {
	if path.join(ITEM_FILE).is_file() {
		RootEntryKind::Item
	} else if path.is_dir() {
		RootEntryKind::Folder
	} else {
		RootEntryKind::File
	}
}

fn is_folder_name(id: &str) -> bool {
	let mut component_list = Path::new(id).components();
	matches!(component_list.next(), Some(Component::Normal(name)) if name == id)
		&& component_list.next().is_none()
}

fn item_path(id: &str) -> String {
	format!("{id}/{ITEM_FILE}")
}

fn at<T>(path: &Path, result: io::Result<T>) -> Result<T, Error> {
	result.map_err(|error| Error::io(path, &error))
}

fn entry_list(directory: &Path) -> Result<Vec<DirEntry>, Error> {
	Ok(at(directory, fs::read_dir(directory))?.flatten().collect())
}

fn entry_list_or_empty(directory: &Path) -> Result<Vec<DirEntry>, Error> {
	match fs::read_dir(directory) {
		Ok(read) => Ok(read.flatten().collect()),
		Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
		Err(error) => Err(Error::io(directory, &error)),
	}
}

fn collect_file(root: &Path, relative_dir: &str, path_list: &mut Vec<String>) -> Result<(), Error> {
	let directory = root.join(relative_dir);
	for entry in entry_list_or_empty(&directory)? {
		let relative = format!("{relative_dir}/{}", entry.file_name().to_string_lossy());
		if entry.path().is_dir() {
			collect_file(root, &relative, path_list)?;
		} else {
			path_list.push(relative);
		}
	}
	Ok(())
}
