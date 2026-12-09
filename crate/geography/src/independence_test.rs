use crate::independence::Independence;

#[test]
fn from_optional() {
	let with_from: Independence =
		toml::from_str("date = \"1291\"\nfrom = \"Holy Roman Empire\"").unwrap();
	let without_from: Independence = toml::from_str("date = \"1960-04-27\"").unwrap();

	assert_eq!(
		with_from,
		Independence {
			date: "1291".to_owned(),
			from: Some("Holy Roman Empire".to_owned()),
		}
	);
	assert_eq!(without_from.from, None);
}

#[test]
fn text_names_date_then_origin() {
	let with_from = Independence {
		date: "1291".to_owned(),
		from: Some("Holy Roman Empire".to_owned()),
	};
	let without_from = Independence {
		date: "1960-04-27".to_owned(),
		from: None,
	};

	assert_eq!(with_from.to_string(), "1291 from Holy Roman Empire");
	assert_eq!(without_from.to_string(), "1960-04-27");
}

#[test]
fn unknown_field_is_a_parse_error() {
	let error = toml::from_str::<Independence>("date = \"1291\"\nday = 1").unwrap_err();

	assert!(error.to_string().contains("day"));
}
