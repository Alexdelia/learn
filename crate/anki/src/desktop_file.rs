extern crate alloc;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use crate::error::Error;

pub trait DesktopFile {
	fn desktop_setting(&self, profile: &str) -> Result<DesktopRead, Error>;
	fn set_desktop_setting(&self, profile: &str, write: &DesktopWrite) -> Result<(), Error>;
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum DesktopState {
	Missing,
	OnigiriSync,
	Ready,
	Running,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct DesktopRead {
	pub base: Option<BTreeMap<String, Value>>,
	pub setting: BTreeMap<String, Value>,
	pub state: DesktopState,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DesktopWrite {
	pub base: BTreeMap<String, Value>,
	pub change: BTreeMap<String, Value>,
}
