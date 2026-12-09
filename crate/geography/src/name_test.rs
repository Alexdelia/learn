use crate::name::Name;

#[test]
fn name_parses_every_form() {
	let name: Name = toml::from_str(
		"official = \"T\\u00fcrkiye\"\nlong = \"Republic of T\\u00fcrkiye\"\nvariant = [\"Turkey\"]\nformer = [\"Ottoman Empire\"]",
	)
	.unwrap();

	assert_eq!(name.official, "T\u{fc}rkiye");
	assert_eq!(name.long.as_deref(), Some("Republic of T\u{fc}rkiye"));
	assert_eq!(name.variant_list, ["Turkey"]);
	assert_eq!(name.former_list, ["Ottoman Empire"]);
}

#[test]
fn name_parses_local_forms() {
	let name: Name =
		toml::from_str("official = \"Belgium\"\nlocal = [\"Belgique\", \"Belgi\\u00eb\"]").unwrap();

	assert_eq!(name.local_list, ["Belgique", "Belgi\u{eb}"]);
}

#[test]
fn name_official_alone_is_enough() {
	let name: Name = toml::from_str("official = \"France\"").unwrap();

	assert_eq!(name.long, None);
	assert_eq!(name.variant_list, Vec::<String>::new());
	assert_eq!(name.former_list, Vec::<String>::new());
	assert_eq!(name.local_list, Vec::<String>::new());
}

#[test]
fn name_official_defaults_to_empty() {
	let name: Name = toml::from_str("long = \"French Republic\"").unwrap();

	assert_eq!(name.official, "");
}
