extern crate alloc;

use alloc::collections::BTreeMap;

use serde_json::Value;

pub type SettingMap = BTreeMap<String, BTreeMap<String, Value>>;
