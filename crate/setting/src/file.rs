extern crate alloc;

use alloc::collections::BTreeSet;

use serde_json::Value;
use store::Store;
use toml_edit::{Decor, DocumentMut, Item};

use crate::error::Error;
use crate::marker::{has_marker, placeholder, repo_line, wrap_conflict};
use crate::section::{Conflict, Section, SettingMap};
use crate::toml_value::to_toml_value;

pub(crate) const ROOT: &str = "anki";
const SECTION_DIR_LIST: [&str; 2] = ["collection", "deck"];
const EXTENSION: &str = ".toml";

pub fn load_repo(store: &Store) -> Result<Option<SettingMap>, Error> {
	let mut setting = SettingMap::new();
	for dir in SECTION_DIR_LIST {
		for file in store.file_tree(&format!("{ROOT}/{dir}"))? {
			if let Some(path) = section_path(&file) {
				let _previous = setting.insert(path, load_section(store, &file)?);
			}
		}
	}
	Ok((!setting.is_empty()).then_some(setting))
}

pub fn write_repo(store: &Store, to_repo: &SettingMap, conflict: &[Conflict]) -> Result<(), Error> {
	let path_set: BTreeSet<&String> = to_repo
		.keys()
		.chain(conflict.iter().map(|entry| &entry.path))
		.collect();
	let mut file_text_list = Vec::new();
	for path in path_set {
		let own_conflict: Vec<&Conflict> = conflict
			.iter()
			.filter(|entry| entry.path == *path)
			.collect();
		let rendered = render_file(store, path, to_repo.get(path), &own_conflict)?;
		file_text_list.push((file_path(path), rendered));
	}
	for (file, text) in file_text_list {
		store.write(&file, text.as_bytes()).map_err(Error::Store)?;
	}
	Ok(())
}

fn render_file(
	store: &Store,
	path: &str,
	section: Option<&Section>,
	conflict: &[&Conflict],
) -> Result<String, Error> {
	let file = file_path(path);
	let key_list = section
		.into_iter()
		.flat_map(Section::keys)
		.chain(conflict.iter().map(|entry| &entry.key));
	for key in key_list {
		check_bare(key)?;
	}
	let text = store.read_text(&file)?.unwrap_or_default();
	let mut document: DocumentMut = text.parse().map_err(|error| Error::parse(&file, &error))?;
	if let Some(known) = section {
		apply_section(&mut document, known)?;
	}
	let line_list: Vec<String> = conflict
		.iter()
		.map(|entry| repo_line(&document, &entry.key))
		.collect();
	for entry in conflict {
		put_value(&mut document, &entry.key, placeholder(&entry.key).into());
	}
	conflict
		.iter()
		.zip(&line_list)
		.try_fold(document.to_string(), |text_so_far, (entry, line)| {
			wrap_conflict(&text_so_far, entry, line)
		})
}

fn check_bare(key: &str) -> Result<(), Error> {
	let bare = !key.is_empty()
		&& key
			.chars()
			.all(|letter| letter.is_ascii_alphanumeric() || letter == '_' || letter == '-');
	if bare {
		Ok(())
	} else {
		Err(Error::BadKey(key.to_owned()))
	}
}

fn file_path(path: &str) -> String {
	format!("{ROOT}/{path}{EXTENSION}")
}

fn section_path(file: &str) -> Option<String> {
	file.strip_prefix(ROOT)
		.and_then(|rest| rest.strip_prefix('/'))
		.and_then(|rest| rest.strip_suffix(EXTENSION))
		.map(str::to_owned)
}

fn load_section(store: &Store, file: &str) -> Result<Section, Error> {
	let text = store.read_text(file)?.unwrap_or_default();
	if has_marker(&text) {
		return Err(Error::Conflict(file.to_owned()));
	}
	toml::from_str(&text).map_err(|error| Error::parse(file, &error))
}

fn apply_section(document: &mut DocumentMut, section: &Section) -> Result<(), Error> {
	for (key, value) in section {
		apply_key(document, key, value)?;
	}
	Ok(())
}

fn apply_key(document: &mut DocumentMut, key: &str, value: &Value) -> Result<(), Error> {
	match to_toml_value(key, value)? {
		Some(converted) => put_value(document, key, converted),
		None => {
			let _removed = document.remove(key);
		}
	}
	Ok(())
}

fn put_value(document: &mut DocumentMut, key: &str, mut value: toml_edit::Value) {
	if let Some(item) = document.get_mut(key).filter(|found| found.is_value()) {
		*value.decor_mut() = item
			.as_value()
			.map_or_else(Decor::default, |old| old.decor().clone());
		*item = Item::Value(value);
	} else {
		let _previous = document.insert(key, Item::Value(value));
	}
}
