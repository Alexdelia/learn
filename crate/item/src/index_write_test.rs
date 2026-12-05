use crate::index::{Entry, parse_index};
use crate::index_write::append_index_entry;
use crate::kind::Kind;

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	iron\telement\tIron\tFe\t26\tIron\n\
	gold\telement\tGold\tAu\t79\tGold\n";

fn entry(id: &str, symbol: Option<&str>, number: Option<u16>) -> Entry {
	Entry {
		id: id.to_owned(),
		kind: Kind::Element,
		name: "Zinc".to_owned(),
		number,
		symbol: symbol.map(str::to_owned),
		wikipedia: String::new(),
	}
}

#[test]
fn append_index_entry_adds_row() {
	let written = append_index_entry(INDEX, &entry("zinc", Some("Zn"), Some(30))).unwrap();

	assert_eq!(written, format!("{INDEX}zinc\telement\tZinc\tZn\t30\t\n"));
	let id_list: Vec<String> = parse_index(&written)
		.unwrap()
		.into_iter()
		.map(|found| found.id)
		.collect();
	assert_eq!(id_list, ["iron", "gold", "zinc"]);
}

#[test]
fn append_index_entry_ends_unterminated_last_row() {
	let unterminated = INDEX.trim_end_matches('\n');

	let written = append_index_entry(unterminated, &entry("zinc", None, None)).unwrap();

	assert_eq!(written, format!("{INDEX}zinc\telement\tZinc\t\t\t\n"));
}

#[test]
fn append_index_entry_rejects_bad_header() {
	let error = append_index_entry("id\tname\n", &entry("zinc", None, None)).unwrap_err();

	assert!(error.to_string().starts_with("index.tsv: "), "{error}");
}

#[test]
fn append_index_entry_rejects_tab_in_cell() {
	let error = append_index_entry(INDEX, &entry("zi\tnc", None, None)).unwrap_err();

	assert!(error.to_string().starts_with("index.tsv: "), "{error}");
}
