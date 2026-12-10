use serde_json::{Map, Value, json};

use crate::wikidata_field::wikidata_row;
use crate::wikidata_group::{Binding, Group};

const ENTITY: &str = "http://www.wikidata.org/entity/";

fn binding(extra_list: &[(&str, &str)]) -> Binding {
	let item = format!("{ENTITY}Q241");
	let peso = format!("{ENTITY}Q201871");
	let base = [
		("item", item.as_str()),
		("alpha2", "CU"),
		("alpha3", "CUB"),
		("currency", peso.as_str()),
		("currencyName", "Cuban peso"),
	];
	let map: Map<String, Value> = base
		.into_iter()
		.chain(extra_list.iter().copied())
		.map(|(key, value)| (key.to_owned(), json!({"type": "literal", "value": value})))
		.collect();
	serde_json::from_value(Value::Object(map)).unwrap()
}

fn ambiguous(binding_list: &[Binding]) -> Vec<String> {
	let mut group = Group::default();
	for found in binding_list {
		group.push(found);
	}
	wikidata_row("Q241", &group).unwrap().ambiguous
}

#[test]
fn currency_two_codes_ambiguous() {
	let binding_list = [
		binding(&[("currencyCode", "CUP")]),
		binding(&[("currencyCode", "CUC")]),
	];

	assert_eq!(ambiguous(&binding_list), vec!["currency".to_owned()]);
}

#[test]
fn currency_two_symbols_ambiguous() {
	let binding_list = [
		binding(&[("currencySymbol", "$")]),
		binding(&[("currencySymbol", "$MN")]),
	];

	assert_eq!(ambiguous(&binding_list), vec!["currency".to_owned()]);
}

#[test]
fn currency_one_code_and_symbol_not_ambiguous() {
	let binding_list = [
		binding(&[("currencyCode", "CUP"), ("currencySymbol", "$")]),
		binding(&[("currencyCode", "CUP"), ("currencySymbol", "$")]),
	];

	assert_eq!(ambiguous(&binding_list), Vec::<String>::new());
}

#[test]
fn row_without_alpha_3_gives_its_alpha_2() {
	let mut stripped = binding(&[]);
	let _removed = stripped.remove("alpha3");
	let mut group = Group::default();
	group.push(&stripped);

	assert_eq!(wikidata_row("Q241", &group).unwrap_err().alpha_2, "CU");
}
