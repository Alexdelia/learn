use crate::currency::Currency;

#[test]
fn parses_name_code_and_symbol() {
	let currency: Currency =
		toml::from_str("name = \"Euro\"\ncode = \"EUR\"\nsymbol = \"\u{20ac}\"").unwrap();

	assert_eq!(
		currency,
		Currency {
			code: Some("EUR".to_owned()),
			name: "Euro".to_owned(),
			symbol: Some("\u{20ac}".to_owned()),
		}
	);
}

#[test]
fn code_and_symbol_are_optional() {
	let currency: Currency = toml::from_str("name = \"Transnistrian ruble\"").unwrap();

	assert_eq!(currency.code, None);
	assert_eq!(currency.symbol, None);
}

#[test]
fn name_is_required() {
	let error = toml::from_str::<Currency>("code = \"EUR\"").unwrap_err();

	assert!(error.to_string().contains("name"));
}

#[test]
fn unknown_field_is_a_parse_error() {
	let error = toml::from_str::<Currency>("name = \"Euro\"\nrate = 1").unwrap_err();

	assert!(error.to_string().contains("rate"));
}
