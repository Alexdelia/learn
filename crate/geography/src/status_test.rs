use toml::de::Error;

use crate::dated::Dated;
use crate::status::{Recognition, UnStatus};

#[derive(serde::Deserialize)]
struct Holder {
	un: UnStatus,
}

fn parsed(text: &str) -> Result<UnStatus, Error> {
	toml::from_str::<Holder>(&format!("un = \"{text}\"")).map(|holder| holder.un)
}

#[test]
fn un_status_parses_lowercase() {
	assert_eq!(parsed("member"), Ok(UnStatus::Member));
	assert_eq!(parsed("observer"), Ok(UnStatus::Observer));
	assert_eq!(parsed("none"), Ok(UnStatus::None));
}

#[test]
fn un_status_defaults_to_none() {
	assert_eq!(UnStatus::default(), UnStatus::None);
}

#[test]
fn recognition_parses_count_and_list() {
	let recognition: Recognition = toml::from_str(
		"not_recognized_by = [\"Turkey\"]\n[count]\nvalue = 113\nyear = 2024\nsource = \"https://s\"",
	)
	.unwrap();

	assert_eq!(
		recognition,
		Recognition {
			count: Dated {
				value: 113,
				year: 2024,
				source: "https://s".to_owned(),
			},
			not_recognized_by: vec!["Turkey".to_owned()],
		}
	);
}

#[test]
fn recognition_list_is_optional() {
	let recognition: Recognition =
		toml::from_str("[count]\nvalue = 1\nyear = 2024\nsource = \"s\"").unwrap();

	assert_eq!(recognition.not_recognized_by, Vec::<String>::new());
}
