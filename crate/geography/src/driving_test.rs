use crate::driving::Driving;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
struct Holder {
	driving: Driving,
}

#[test]
fn left_and_right() {
	for (text, driving) in [("left", Driving::Left), ("right", Driving::Right)] {
		let holder: Holder = toml::from_str(&format!("driving = \"{text}\"")).unwrap();

		assert_eq!(holder.driving, driving);
		assert_eq!(driving.to_string(), text);
		assert_eq!(driving.key(), text);
	}
}

#[test]
fn other_side_is_a_parse_error() {
	let error = toml::from_str::<Holder>("driving = \"middle\"").unwrap_err();

	assert!(error.to_string().contains("middle"));
}

#[test]
fn serialized_as_key() {
	for (driving, key) in [(Driving::Left, "left"), (Driving::Right, "right")] {
		assert_eq!(
			toml::to_string(&Holder { driving }).unwrap(),
			format!("driving = \"{key}\"\n")
		);
	}
}
