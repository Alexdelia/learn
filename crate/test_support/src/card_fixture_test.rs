use std::fs;

use crate::card_fixture::write_card_fixture;

#[test]
fn writes_every_card_file() {
	let directory = tempfile::tempdir().unwrap();
	let card = directory.path().join("card");

	write_card_fixture(&card).unwrap();

	let mut name_list: Vec<String> = fs::read_dir(&card)
		.unwrap()
		.map(|entry| entry.unwrap().file_name().into_string().unwrap())
		.collect();
	name_list.sort_unstable();
	assert_eq!(
		name_list,
		[
			"fact_back.html",
			"fact_front.html",
			"head.css",
			"name_back.html",
			"name_front.html",
			"number_back.html",
			"number_front.html",
			"picture_back.html",
			"picture_front.html",
			"style.css",
			"symbol_back.html",
			"symbol_front.html",
			"table.css",
			"table_back.html",
			"table_front.html",
			"type.css",
		]
	);
	assert_eq!(
		fs::read_to_string(card.join("symbol_front.html")).unwrap(),
		"{{#symbol}}{{symbol}}{{/symbol}}"
	);
}

#[test]
fn unwritable_card_dir_is_error() {
	let directory = tempfile::tempdir().unwrap();
	let card = directory.path().join("card");
	fs::write(&card, "file").unwrap();

	assert!(write_card_fixture(&card).is_err());
}

#[test]
fn unwritable_card_file_is_error() {
	let directory = tempfile::tempdir().unwrap();
	let card = directory.path().join("card");
	fs::create_dir_all(card.join("fact_front.html")).unwrap();

	assert!(write_card_fixture(&card).is_err());
}
