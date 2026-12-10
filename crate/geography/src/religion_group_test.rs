use crate::religion_group::ReligionGroup;

const GROUP_LIST: [(ReligionGroup, &str); 7] = [
	(ReligionGroup::Buddhist, "buddhist"),
	(ReligionGroup::Christian, "christian"),
	(ReligionGroup::Hindu, "hindu"),
	(ReligionGroup::Jewish, "jewish"),
	(ReligionGroup::Muslim, "muslim"),
	(ReligionGroup::Other, "other"),
	(ReligionGroup::Unaffiliated, "unaffiliated"),
];

#[derive(Debug, serde::Deserialize, serde::Serialize)]
struct Holder {
	group: ReligionGroup,
}

#[test]
fn key_parses_back_to_its_group() {
	for (group, key) in GROUP_LIST {
		let holder: Holder = toml::from_str(&format!("group = \"{}\"", group.key())).unwrap();

		assert_eq!(group.key(), key);
		assert_eq!(holder.group, group);
	}
}

#[test]
fn serialized_as_key() {
	for (group, key) in GROUP_LIST {
		assert_eq!(
			toml::to_string(&Holder { group }).unwrap(),
			format!("group = \"{key}\"\n")
		);
	}
}
