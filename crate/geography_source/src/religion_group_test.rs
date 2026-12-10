use crate::religion_group::{ReligionGroup, religion_group};

#[test]
fn pew_column_named_group() {
	assert_eq!(religion_group("Christians"), Some(ReligionGroup::Christian));
	assert_eq!(religion_group("Muslims"), Some(ReligionGroup::Muslim));
	assert_eq!(
		religion_group("Unaffiliated"),
		Some(ReligionGroup::Unaffiliated)
	);
	assert_eq!(
		religion_group("Religiously unaffiliated"),
		Some(ReligionGroup::Unaffiliated)
	);
	assert_eq!(religion_group("Hindus"), Some(ReligionGroup::Hindu));
	assert_eq!(religion_group("Buddhists"), Some(ReligionGroup::Buddhist));
	assert_eq!(religion_group("Jews"), Some(ReligionGroup::Jewish));
	assert_eq!(religion_group("Folk Religions"), Some(ReligionGroup::Other));
	assert_eq!(
		religion_group("Other religions"),
		Some(ReligionGroup::Other)
	);
}

#[test]
fn case_ignored() {
	assert_eq!(religion_group("folk religions"), Some(ReligionGroup::Other));
	assert_eq!(
		religion_group("OTHER RELIGIONS"),
		Some(ReligionGroup::Other)
	);
}

#[test]
fn non_group_column_is_none() {
	assert_eq!(religion_group("Country"), None);
	assert_eq!(religion_group("Total"), None);
}

#[test]
fn serialized_lowercase_singular() {
	assert_eq!(
		serde_json::to_string(&[ReligionGroup::Christian, ReligionGroup::Other]).unwrap(),
		r#"["christian","other"]"#
	);
}

#[test]
fn display_is_the_lowercase_item_key() {
	assert_eq!(ReligionGroup::Christian.to_string(), "christian");
	assert_eq!(ReligionGroup::Jewish.to_string(), "jewish");
	assert_eq!(ReligionGroup::Other.to_string(), "other");
	assert_eq!(ReligionGroup::Unaffiliated.to_string(), "unaffiliated");
	assert_eq!(ReligionGroup::Buddhist.to_string(), "buddhist");
	assert_eq!(ReligionGroup::Hindu.to_string(), "hindu");
	assert_eq!(ReligionGroup::Muslim.to_string(), "muslim");
}
