use crate::government::Government;

#[test]
fn parses_full_table() {
	let government: Government = toml::from_str(
		"name = \"Kurdistan Regional Government\"\nsince = \"1992\"\ncontrol = [\"Erbil\", \"Duhok\"]\nsource = \"https://s\"",
	)
	.unwrap();

	assert_eq!(
		government,
		Government {
			control_list: vec!["Erbil".to_owned(), "Duhok".to_owned()],
			name: "Kurdistan Regional Government".to_owned(),
			since: "1992".to_owned(),
			source: "https://s".to_owned(),
		}
	);
}

#[test]
fn control_and_source_default_to_empty() {
	let government: Government =
		toml::from_str("name = \"Generalitat\"\nsince = \"1977\"").unwrap();

	assert_eq!(government.control_list, Vec::<String>::new());
	assert_eq!(government.source, "");
}
