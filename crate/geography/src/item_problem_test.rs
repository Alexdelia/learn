extern crate alloc;

use alloc::collections::BTreeSet;

use crate::item::parse_item;
use crate::item_problem::item_problem_list;

const GOOD: &str = "id = \"france\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"France\"\n\n[[capital]]\ncity = \"Paris\"\nrole = \"official\"\n\n[recognition.count]\nvalue = 193\nyear = 2024\nsource = \"https://s\"\n\n[[picture]]\nslot = 1\nkind = \"flag\"\nfile = \"picture-1.svg\"\nsource = \"https://s\"\nauthor = \"A\"\nlicense = \"CC0\"\n";

fn file_set() -> BTreeSet<String> {
	["item.toml", "picture-1.svg"]
		.map(str::to_owned)
		.into_iter()
		.collect()
}

fn problem_list(text: &str) -> Vec<String> {
	let item = parse_item(text).unwrap();
	item_problem_list(&item, text, "france", &file_set())
}

#[test]
fn clean_item_has_no_problem() {
	assert_eq!(problem_list(GOOD), Vec::<String>::new());
}

#[test]
fn validation_problem_is_reported() {
	let text = GOOD.replace("official = \"France\"", "official = \"\"");

	let list = problem_list(&text);

	assert_eq!(list.len(), 1);
	assert!(list[0].contains("name.official"));
}

#[test]
fn picture_form_problem_is_reported() {
	let head = GOOD.split("[[picture]]").next().unwrap();
	let text = format!("picture = []\n{head}");

	let list = problem_list(&text);

	assert!(list.iter().any(|problem| problem.contains("picture")));
}

#[test]
fn both_kinds_are_reported_together() {
	let head = GOOD.split("[[picture]]").next().unwrap();
	let text = format!(
		"picture = []\n{}",
		head.replace("official = \"France\"", "official = \"\"")
	);

	let list = problem_list(&text);

	assert!(list.iter().any(|problem| problem.contains("name.official")));
	assert!(list.iter().any(|problem| problem.contains("picture")));
}
