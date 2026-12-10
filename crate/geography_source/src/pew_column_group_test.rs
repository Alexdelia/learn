use geography::ReligionGroup;

use crate::pew_column_group::pew_column_group;

#[test]
fn pew_column_named_group() {
	assert_eq!(
		pew_column_group("Christians"),
		Some(ReligionGroup::Christian)
	);
	assert_eq!(pew_column_group("Muslims"), Some(ReligionGroup::Muslim));
	assert_eq!(
		pew_column_group("Unaffiliated"),
		Some(ReligionGroup::Unaffiliated)
	);
	assert_eq!(
		pew_column_group("Religiously unaffiliated"),
		Some(ReligionGroup::Unaffiliated)
	);
	assert_eq!(pew_column_group("Hindus"), Some(ReligionGroup::Hindu));
	assert_eq!(pew_column_group("Buddhists"), Some(ReligionGroup::Buddhist));
	assert_eq!(pew_column_group("Jews"), Some(ReligionGroup::Jewish));
	assert_eq!(
		pew_column_group("Folk Religions"),
		Some(ReligionGroup::Other)
	);
	assert_eq!(
		pew_column_group("Other religions"),
		Some(ReligionGroup::Other)
	);
}

#[test]
fn case_ignored() {
	assert_eq!(
		pew_column_group("folk religions"),
		Some(ReligionGroup::Other)
	);
	assert_eq!(
		pew_column_group("OTHER RELIGIONS"),
		Some(ReligionGroup::Other)
	);
}

#[test]
fn non_group_column_is_none() {
	assert_eq!(pew_column_group("Country"), None);
	assert_eq!(pew_column_group("Total"), None);
}
