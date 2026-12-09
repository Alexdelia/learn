use serde::Deserialize;

use crate::share::Share;

#[derive(Debug, Deserialize)]
struct Holder {
	share: Share,
}

fn parsed(text: &str) -> Result<Share, String> {
	toml::from_str::<Holder>(&format!("share = {text}"))
		.map(|holder| holder.share)
		.map_err(|error| error.to_string())
}

#[test]
fn parses_one_decimal() {
	assert_eq!(parsed("87.5"), Ok(Share::from_tenth(875)));
}

#[test]
fn refuses_two_decimals() {
	let error = parsed("87.55").unwrap_err();

	assert!(error.contains("number has more than 1 decimal"), "{error}");
}

#[test]
fn integer_accepted() {
	assert_eq!(parsed("87"), Ok(Share::from_tenth(870)));
	assert_eq!(parsed("100"), Ok(Share::from_tenth(1000)));
}

#[test]
fn over_hundred_refused() {
	let error = parsed("100.1").unwrap_err();

	assert!(error.contains("share is over 100%"), "{error}");
	assert!(!error.contains("share share"), "{error}");
}

#[test]
fn display_keeps_one_decimal() {
	assert_eq!(Share::from_tenth(875).to_string(), "87.5%");
	assert_eq!(Share::from_tenth(40).to_string(), "4.0%");
	assert_eq!(Share::from_tenth(1000).to_string(), "100.0%");
}

#[test]
fn whole_percent_rounds_half_up() {
	for (tenth, expected) in [(164, 16), (165, 17), (4, 0), (5, 1), (1_000, 100)] {
		assert_eq!(
			Share::from_tenth(tenth).whole_percent(),
			expected,
			"{tenth}"
		);
	}
}
