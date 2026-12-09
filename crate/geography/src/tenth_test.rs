use serde::Deserialize;

use crate::tenth::Tenth;

#[derive(Debug, Deserialize)]
struct Holder {
	value: Tenth,
}

fn parsed(text: &str) -> Result<Tenth, String> {
	toml::from_str::<Holder>(&format!("value = {text}"))
		.map(|holder| holder.value)
		.map_err(|error| error.to_string())
}

#[test]
fn one_decimal_parsed_in_tenth() {
	assert_eq!(parsed("87.5"), Ok(Tenth(875)));
	assert_eq!(parsed("0.4"), Ok(Tenth(4)));
}

#[test]
fn whole_float_parsed_in_tenth() {
	assert_eq!(parsed("4.0"), Ok(Tenth(40)));
}

#[test]
fn integer_parsed_in_tenth() {
	assert_eq!(parsed("551695"), Ok(Tenth(5_516_950)));
}

#[test]
fn two_decimals_refused() {
	let error = parsed("87.55").unwrap_err();

	assert!(error.contains("number has more than 1 decimal"), "{error}");
}

#[test]
fn negative_refused() {
	for text in ["-1", "-1.5"] {
		assert!(
			parsed(text)
				.unwrap_err()
				.contains("expected a non-negative number")
		);
	}
}

#[test]
fn overflow_refused() {
	for text in ["1e30", "1844674407370955200.5", "2000000000000000000"] {
		assert!(
			parsed(text)
				.unwrap_err()
				.contains("expected a non-negative number")
		);
	}
}

#[test]
fn text_refused_with_expectation() {
	let error = parsed("\"high\"").unwrap_err();

	assert!(error.contains("at most 1 decimal"), "{error}");
}

#[test]
fn display_keeps_one_decimal() {
	assert_eq!(Tenth(875).to_string(), "87.5");
	assert_eq!(Tenth(40).to_string(), "4.0");
	assert_eq!(Tenth(4).to_string(), "0.4");
}

#[test]
fn whole_and_decimal_split() {
	assert_eq!(Tenth(5_516_955).whole(), 551_695);
	assert_eq!(Tenth(5_516_955).decimal(), 5);
}
