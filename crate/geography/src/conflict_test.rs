use crate::conflict::Conflict;

#[test]
fn parses_full_table() {
	let conflict: Conflict = toml::from_str(
		"start = \"1984\"\nend = \"2015\"\nside = [\"PKK\", \"Turkey\"]\noutcome = \"ceasefire\"\nsource = \"https://s\"",
	)
	.unwrap();

	assert_eq!(
		conflict,
		Conflict {
			end: Some("2015".to_owned()),
			outcome: "ceasefire".to_owned(),
			side_list: vec!["PKK".to_owned(), "Turkey".to_owned()],
			source: "https://s".to_owned(),
			start: "1984".to_owned(),
		}
	);
}

#[test]
fn end_is_optional() {
	let conflict: Conflict =
		toml::from_str("start = \"1984\"\nside = [\"PKK\"]\noutcome = \"insurgency\"").unwrap();

	assert_eq!(conflict.end, None);
	assert_eq!(conflict.source, "");
}
