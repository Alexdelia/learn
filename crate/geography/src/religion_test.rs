use crate::religion::Religion;
use crate::religion_group::ReligionGroup;
use crate::share::Share;

#[test]
fn parses_group_share_year_source() {
	let religion: Religion = toml::from_str(
		"group = \"christian\"\nshare = 69.6\nyear = 2020\nsource = \"https://pew\"",
	)
	.unwrap();

	assert_eq!(
		religion,
		Religion {
			group: ReligionGroup::Christian,
			share: Share::from_tenth(696),
			source: "https://pew".to_owned(),
			year: 2020,
		}
	);
}

#[test]
fn folk_group_refused() {
	let error =
		toml::from_str::<Religion>("group = \"folk\"\nshare = 1.0\nyear = 2020").unwrap_err();

	assert!(error.to_string().contains("folk"));
}
