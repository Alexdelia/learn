use std::collections::HashSet;

use crate::index::{Entry, parse_index};
use crate::kind::Kind;

const COMMITTED: &str = include_str!("../../../chemistry/index.tsv");
const HEADER_LINE: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n";

fn committed() -> Vec<Entry> {
	parse_index(COMMITTED).unwrap()
}

fn index_text(row_list: &[&str]) -> String {
	format!("{HEADER_LINE}{}\n", row_list.join("\n"))
}

#[test]
fn parses_element_row() {
	let entry_list = parse_index(&index_text(&[
		"hydrogen\telement\tHydrogen\tH\t1\tHydrogen",
	]))
	.unwrap();

	assert_eq!(entry_list.len(), 1);
	assert_eq!(entry_list[0].id, "hydrogen");
	assert_eq!(entry_list[0].kind, Kind::Element);
	assert_eq!(entry_list[0].name, "Hydrogen");
	assert_eq!(entry_list[0].symbol.as_deref(), Some("H"));
	assert_eq!(entry_list[0].number, Some(1));
	assert_eq!(entry_list[0].wikipedia, "Hydrogen");
}

#[test]
fn parses_row_without_symbol_and_number() {
	let entry_list = parse_index(&index_text(&[
		"unobtainium\telement\tUnobtainium\t\t\tUnobtainium",
	]))
	.unwrap();

	assert_eq!(entry_list[0].kind, Kind::Element);
	assert_eq!(entry_list[0].symbol, None);
	assert_eq!(entry_list[0].number, None);
	assert_eq!(entry_list[0].wikipedia, "Unobtainium");
}

#[test]
fn keeps_file_order() {
	let entry_list = parse_index(&index_text(&[
		"zinc\telement\tZ\t\t\tZ",
		"aaa\telement\tA\t\t\tA",
		"mmm\telement\tM\t\t\tM",
	]))
	.unwrap();

	let id_list: Vec<&str> = entry_list.iter().map(|entry| entry.id.as_str()).collect();
	assert_eq!(id_list, ["zinc", "aaa", "mmm"]);
}

#[test]
fn unknown_kind_is_error() {
	let error = parse_index(&index_text(&["x\tgas\tX\t\t\tX"])).unwrap_err();

	assert_eq!(error.to_string(), "index.tsv: line 2: unknown kind gas");
}

#[test]
fn bad_number_names_line() {
	let text = index_text(&["a\telement\tA\t\t\tA", "b\telement\tB\tBb\t70000\tB"]);

	let error = parse_index(&text).unwrap_err();

	assert!(error.to_string().starts_with("index.tsv: line 3: "));
}

#[test]
fn wrong_header_is_error() {
	let error = parse_index("id\tkind\n").unwrap_err();

	assert_eq!(error.to_string(), "index.tsv: wrong header: id\tkind");
}

#[test]
fn wrong_cell_count_names_line() {
	let error = parse_index(&index_text(&["a\telement"])).unwrap_err();

	assert_eq!(error.to_string(), "index.tsv: line 2: 2 cells, expected 6");
}

#[test]
fn committed_index_holds_118_elements() {
	let number_list: Vec<u16> = committed()
		.iter()
		.filter(|entry| entry.kind == Kind::Element)
		.map(|entry| entry.number.unwrap())
		.collect();

	assert_eq!(number_list, (1..=118).collect::<Vec<u16>>());
}

#[test]
fn committed_index_holds_only_elements() {
	let entry_list = committed();

	assert!(entry_list.iter().all(|entry| entry.kind == Kind::Element));
	assert!(entry_list.iter().all(|entry| entry.symbol.is_some()));
	assert!(entry_list.iter().all(|entry| entry.number.is_some()));
}

#[test]
fn committed_ids_and_symbols_are_unique() {
	let entry_list = committed();

	let id_set: HashSet<&str> = entry_list.iter().map(|entry| entry.id.as_str()).collect();
	let symbol_set: HashSet<&str> = entry_list
		.iter()
		.filter_map(|entry| entry.symbol.as_deref())
		.collect();

	assert_eq!(id_set.len(), 118);
	assert_eq!(symbol_set.len(), 118);
}

#[test]
fn committed_ids_are_lowercase_hyphenated() {
	for entry in committed() {
		assert!(
			entry
				.id
				.split('-')
				.all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_lowercase())),
			"{}",
			entry.id
		);
	}
}

#[test]
fn committed_iupac_ids() {
	let id_set: HashSet<String> = committed().into_iter().map(|entry| entry.id).collect();

	for id in ["aluminium", "caesium", "sulfur"] {
		assert!(id_set.contains(id), "{id}");
	}
}
