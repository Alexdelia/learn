use crate::capital::Capital;
use crate::capital_role::CapitalRole;

#[test]
fn capital_parses_with_note() {
	let capital: Capital =
		toml::from_str("city = \"Jerusalem\"\nrole = \"official\"\nnote = \"status disputed\"")
			.unwrap();

	assert_eq!(
		capital,
		Capital {
			city: "Jerusalem".to_owned(),
			role: CapitalRole::Official,
			note: Some("status disputed".to_owned()),
		}
	);
}

#[test]
fn capital_rejects_unknown_role() {
	let error = toml::from_str::<Capital>("city = \"Paris\"\nrole = \"fun\"").unwrap_err();

	assert!(error.to_string().contains("fun"));
}

#[test]
fn capital_note_is_optional() {
	let capital: Capital = toml::from_str("city = \"Paris\"\nrole = \"official\"").unwrap();

	assert_eq!(capital.note, None);
}
