use crate::code::Code;

#[test]
fn parses_full_table() {
	let code: Code = toml::from_str(
		"alpha_2 = \"FR\"\nalpha_3 = \"FRA\"\ntld = [\".fr\"]\nioc = \"FRA\"\nphone = \"+33\"\nvehicle = \"F\"\nsource = \"https://www.wikidata.org/wiki/Q142\"",
	)
	.unwrap();

	assert_eq!(
		code,
		Code {
			alpha_2: Some("FR".to_owned()),
			alpha_3: Some("FRA".to_owned()),
			ioc: Some("FRA".to_owned()),
			phone: Some("+33".to_owned()),
			source: "https://www.wikidata.org/wiki/Q142".to_owned(),
			tld_list: vec![".fr".to_owned()],
			vehicle: Some("F".to_owned()),
		}
	);
}

#[test]
fn every_part_is_optional() {
	let code: Code = toml::from_str("").unwrap();

	assert_eq!(
		code,
		Code {
			alpha_2: None,
			alpha_3: None,
			ioc: None,
			phone: None,
			source: String::new(),
			tld_list: Vec::new(),
			vehicle: None,
		}
	);
}

#[test]
fn unknown_part_is_a_parse_error() {
	let error = toml::from_str::<Code>("fifa = \"FRA\"").unwrap_err();

	assert!(error.to_string().contains("fifa"));
}
