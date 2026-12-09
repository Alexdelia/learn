use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ReligionGroup {
	Buddhist,
	Christian,
	Hindu,
	Jewish,
	Muslim,
	Other,
	Unaffiliated,
}

pub(crate) fn religion_group(pew_column: &str) -> Option<ReligionGroup> {
	match pew_column.to_lowercase().as_str() {
		"buddhists" => Some(ReligionGroup::Buddhist),
		"christians" => Some(ReligionGroup::Christian),
		"hindus" => Some(ReligionGroup::Hindu),
		"jews" => Some(ReligionGroup::Jewish),
		"muslims" => Some(ReligionGroup::Muslim),
		"folk religions" | "other religions" => Some(ReligionGroup::Other),
		"unaffiliated" | "religiously unaffiliated" => Some(ReligionGroup::Unaffiliated),
		_ => None,
	}
}
