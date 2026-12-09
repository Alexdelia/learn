use crate::language::Language;
use crate::share::Share;
use crate::spoken_language::SpokenLanguage;

const FRANCE: &str = r#"official = ["French"]
second = ["English"]
minority = ["Breton", "Basque"]
source = "https://law"

[[spoken]]
name = "French"
share = 87.5
year = 2021
source = "https://census"
"#;

#[test]
fn parses_full_table() {
	let language: Language = toml::from_str(FRANCE).unwrap();

	assert_eq!(
		language,
		Language {
			minority_list: vec!["Breton".to_owned(), "Basque".to_owned()],
			official_list: vec!["French".to_owned()],
			second_list: vec!["English".to_owned()],
			source: "https://law".to_owned(),
			spoken_list: vec![SpokenLanguage {
				name: "French".to_owned(),
				share: Share::from_tenth(875),
				source: "https://census".to_owned(),
				year: 2021,
			}],
		}
	);
}

#[test]
fn every_list_optional() {
	let language: Language = toml::from_str("").unwrap();

	assert_eq!(language, Language::default());
}

#[test]
fn unknown_field_refused() {
	let error = toml::from_str::<Language>("reason = \"x\"").unwrap_err();

	assert!(error.to_string().contains("reason"));
}
