use crate::capital_role::CapitalRole;

const ROLE_LIST: [(&str, CapitalRole); 5] = [
	("official", CapitalRole::Official),
	("executive", CapitalRole::Executive),
	("legislative", CapitalRole::Legislative),
	("judicial", CapitalRole::Judicial),
	("seat of government", CapitalRole::SeatOfGovernment),
];

#[derive(Debug, serde::Deserialize)]
struct Holder {
	role: CapitalRole,
}

#[test]
fn every_role_parses_and_displays_its_text() {
	for (text, role) in ROLE_LIST {
		let holder: Holder = toml::from_str(&format!("role = \"{text}\"")).unwrap();

		assert_eq!(holder.role, role);
		assert_eq!(role.to_string(), text);
	}
}

#[test]
fn unknown_role_is_a_parse_error() {
	let error = toml::from_str::<Holder>("role = \"capital of fun\"").unwrap_err();

	assert!(error.to_string().contains("capital of fun"));
}
