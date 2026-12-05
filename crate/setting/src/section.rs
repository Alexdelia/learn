extern crate alloc;

use alloc::collections::BTreeMap;

use serde_json::Value;

pub type Section = BTreeMap<String, Value>;

pub type SettingMap = BTreeMap<String, Section>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Conflict {
	pub anki: Value,
	pub key: String,
	pub path: String,
	pub repo: Value,
}
