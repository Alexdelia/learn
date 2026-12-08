use crate::capital::Capital;

#[test]
fn capital_parses_with_note() {
	let capital: Capital =
		toml::from_str("city = \"Jerusalem\"\nrole = \"official\"\nnote = \"status disputed\"")
			.unwrap();

	assert_eq!(
		capital,
		Capital {
			city: "Jerusalem".to_owned(),
			role: "official".to_owned(),
			note: Some("status disputed".to_owned()),
		}
	);
}

#[test]
fn capital_note_is_optional() {
	let capital: Capital = toml::from_str("city = \"Paris\"\nrole = \"official\"").unwrap();

	assert_eq!(capital.note, None);
}
