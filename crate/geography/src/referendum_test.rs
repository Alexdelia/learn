use crate::referendum::Referendum;
use crate::share::Share;

#[test]
fn parses_full_table() {
	let referendum: Referendum = toml::from_str(
		"date = \"2017-10-01\"\nquestion = \"Independence?\"\nyes = 92.0\nturnout = 43.0\nrecognized = false\nsource = \"https://s\"",
	)
	.unwrap();

	assert_eq!(
		referendum,
		Referendum {
			date: "2017-10-01".to_owned(),
			question: "Independence?".to_owned(),
			recognized: false,
			source: "https://s".to_owned(),
			turnout: Share::from_tenth(430),
			yes: Share::from_tenth(920),
		}
	);
}

#[test]
fn rejects_unknown_field() {
	let error = toml::from_str::<Referendum>(
		"date = \"2017\"\nquestion = \"Q\"\nyes = 1.0\nturnout = 1.0\nrecognized = true\nno = 1.0",
	)
	.unwrap_err();

	assert!(error.to_string().contains("no"));
}
