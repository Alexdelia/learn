use toml_edit::{DocumentMut, Item};

use crate::error::Error;
use crate::section::Conflict;
use crate::toml_value::to_toml_value;

const REPO_OPEN: &str = "<<<<<<< repo";
const SEPARATOR: &str = "=======";
const ANKI_CLOSE: &str = ">>>>>>> anki";

pub(crate) fn has_marker(text: &str) -> bool {
	text.lines().any(|line| line.starts_with(REPO_OPEN))
}

pub(crate) fn placeholder(key: &str) -> String {
	format!("@conflict:{key}@")
}

pub(crate) fn repo_line(document: &DocumentMut, key: &str) -> String {
	let Some((found, item)) = document.get_key_value(key) else {
		return String::new();
	};
	let mut bare = found.clone();
	bare.leaf_decor_mut().set_prefix("");
	let mut single = DocumentMut::new();
	let _previous = single.insert_formatted(&bare, item.clone());
	single.to_string()
}

pub(crate) fn wrap_conflict(
	text: &str,
	conflict: &Conflict,
	repo_text: &str,
) -> Result<String, Error> {
	let marked = placeholder(&conflict.key);
	let replacement = format!(
		"{REPO_OPEN}\n{repo_text}{SEPARATOR}\n{}{ANKI_CLOSE}\n",
		key_line(&conflict.key, &conflict.anki)?,
	);
	Ok(text
		.split_inclusive('\n')
		.map(|line| {
			if line.contains(&marked) {
				replacement.clone()
			} else {
				line.to_owned()
			}
		})
		.collect())
}

fn key_line(key: &str, value: &serde_json::Value) -> Result<String, Error> {
	let mut document = DocumentMut::new();
	if let Some(converted) = to_toml_value(key, value)? {
		let _previous = document.insert(key, Item::Value(converted));
	}
	Ok(document.to_string())
}
