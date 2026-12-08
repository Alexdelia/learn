use crate::dated::Dated;

#[test]
fn dated_parses_value_year_source() {
	let dated: Dated<u64> =
		toml::from_str("value = 68000000\nyear = 2024\nsource = \"https://s\"").unwrap();

	assert_eq!(
		dated,
		Dated {
			value: 68_000_000,
			year: 2024,
			source: "https://s".to_owned(),
		}
	);
}

#[test]
fn dated_source_defaults_to_empty() {
	let dated: Dated<u16> = toml::from_str("value = 113\nyear = 2024").unwrap();

	assert_eq!(dated.source, "");
}

#[test]
fn dated_rejects_unknown_field() {
	let error = toml::from_str::<Dated<u16>>("value = 1\nyear = 2\nrank = 3").unwrap_err();

	assert!(error.to_string().contains("rank"));
}
