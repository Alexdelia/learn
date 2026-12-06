extern crate alloc;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

pub type SettingMap = BTreeMap<String, BTreeMap<String, Value>>;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct MovedBack {
	pub deck: String,
	pub preset: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct SettingRead {
	#[serde(rename = "movedBack")]
	pub moved_back: Vec<MovedBack>,
	#[serde(rename = "settings")]
	pub setting: SettingMap,
}
