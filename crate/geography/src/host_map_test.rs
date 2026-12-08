extern crate alloc;

use alloc::collections::BTreeMap;

use subject::{Error, ItemView};

use crate::host_map::host_map;

fn view(text: &str) -> ItemView {
	ItemView {
		field: BTreeMap::new(),
		id: String::new(),
		media_list: Vec::new(),
		tag_list: Vec::new(),
		text: text.to_owned(),
	}
}

fn entry(id: &str, official: &str, extra: &str) -> ItemView {
	view(&format!(
		"{extra}id = \"{id}\"\nkind = \"country\"\n\n[name]\nofficial = \"{official}\"\n"
	))
}

#[test]
fn controller_and_hosts_resolve_by_official_name() {
	let view_list = [
		entry("morocco", "Morocco", ""),
		entry("turkey", "T\u{fc}rkiye", ""),
		entry(
			"western_sahara",
			"Western Sahara",
			"controller = \"Morocco\"\n",
		),
		entry(
			"kurdistan",
			"Kurdistan",
			"host = [\"T\u{fc}rkiye\", \"Iraq\"]\n",
		),
	];

	assert_eq!(
		host_map(&view_list).unwrap(),
		BTreeMap::from([
			("kurdistan".to_owned(), vec!["turkey".to_owned()]),
			("western_sahara".to_owned(), vec!["morocco".to_owned()]),
		])
	);
}

#[test]
fn duplicate_official_name_is_an_error() {
	let view_list = [
		entry("france", "France", ""),
		entry("france_bis", "France", ""),
	];

	assert_eq!(
		host_map(&view_list),
		Err(Error::Item {
			id: "france_bis".to_owned(),
			message: "official name France also used by france".to_owned(),
		})
	);
}

#[test]
fn unparsable_item_is_an_error() {
	assert!(
		host_map(&[view("not toml")])
			.unwrap_err()
			.to_string()
			.starts_with("item: ")
	);
}
