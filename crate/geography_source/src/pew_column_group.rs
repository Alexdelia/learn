use geography::ReligionGroup;

pub(crate) fn pew_column_group(pew_column: &str) -> Option<ReligionGroup> {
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
